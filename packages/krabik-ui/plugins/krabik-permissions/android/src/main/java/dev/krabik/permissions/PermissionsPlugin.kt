package dev.krabik.permissions

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.app.ActivityCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding
import dev.krabik.ui.KrabikResult

/**
 * The Android side of the permissions plugin.
 *
 * Android does not say whether a permission was never asked for or was
 * denied for good: both are "not granted, no rationale". The plugin
 * remembers which permissions it asked for to tell them apart.
 */
class PermissionsPlugin : KrabikPlugin, Permissions {
    private lateinit var binding: KrabikPluginBinding
    private val pending = HashMap<Int, Pair<Permission, KrabikResult<Status>>>()
    private var nextRequest = REQUEST_BASE

    override fun onAttach(binding: KrabikPluginBinding) {
        this.binding = binding
        Permissions.setUp(binding, this)
        binding.addPermissionsResultListener { requestCode, _, _ ->
            val (permission, result) = pending.remove(requestCode) ?: return@addPermissionsResultListener false
            asked(permission)
            result.success(status(permission))
            true
        }
    }

    private val context: Context get() = binding.context

    override fun check(permission: Permission, result: KrabikResult<Status>) {
        result.success(status(permission))
    }

    override fun request(permission: Permission, result: KrabikResult<Status>) {
        val current = status(permission)
        val names = manifestNames(permission)
        if (current != Status.Denied || names.isEmpty()) {
            result.success(current)
            return
        }
        val activity = binding.activity
        if (activity == null) {
            result.error("no_activity", "a permission can only be requested while the app is on screen")
            return
        }
        val requestCode = nextRequest++
        pending[requestCode] = permission to result
        ActivityCompat.requestPermissions(activity, names.toTypedArray(), requestCode)
    }

    override fun openSettings(result: KrabikResult<Unit>) {
        val intent = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
            .setData(Uri.fromParts("package", context.packageName, null))
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        context.startActivity(intent)
        result.success(Unit)
    }

    /** The manifest permissions behind `permission`; empty when it needs none. */
    private fun manifestNames(permission: Permission): List<String> = when (permission) {
        Permission.Camera -> listOf(Manifest.permission.CAMERA)
        Permission.Microphone -> listOf(Manifest.permission.RECORD_AUDIO)
        Permission.Location -> listOf(
            Manifest.permission.ACCESS_FINE_LOCATION,
            Manifest.permission.ACCESS_COARSE_LOCATION,
        )
        Permission.Notifications ->
            if (Build.VERSION.SDK_INT >= 33) listOf(Manifest.permission.POST_NOTIFICATIONS) else emptyList()
        Permission.Photos ->
            if (Build.VERSION.SDK_INT >= 33) {
                listOf(Manifest.permission.READ_MEDIA_IMAGES)
            } else {
                listOf(Manifest.permission.READ_EXTERNAL_STORAGE)
            }
    }

    private fun status(permission: Permission): Status {
        val names = manifestNames(permission)
        if (names.isEmpty()) {
            // Notifications before Android 13 have no runtime permission.
            return if (NotificationManagerCompat.from(context).areNotificationsEnabled()) {
                Status.Granted
            } else {
                Status.PermanentlyDenied
            }
        }
        val declared = declaredPermissions()
        val usable = names.filter { it in declared }
        if (usable.isEmpty()) return Status.NotDeclared
        if (usable.any { ContextCompat.checkSelfPermission(context, it) == PackageManager.PERMISSION_GRANTED }) {
            return Status.Granted
        }
        val activity = binding.activity
        val rationale = activity != null &&
            usable.any { ActivityCompat.shouldShowRequestPermissionRationale(activity, it) }
        return if (wasAsked(permission) && !rationale) Status.PermanentlyDenied else Status.Denied
    }

    private fun declaredPermissions(): Set<String> {
        val info = context.packageManager.getPackageInfo(context.packageName, PackageManager.GET_PERMISSIONS)
        return info.requestedPermissions?.toSet().orEmpty()
    }

    private fun preferences() = context.getSharedPreferences("krabik.permissions", Context.MODE_PRIVATE)

    private fun wasAsked(permission: Permission) = preferences().getBoolean(permission.name, false)

    private fun asked(permission: Permission) {
        preferences().edit().putBoolean(permission.name, true).apply()
    }

    private companion object {
        /** Request codes of this plugin; other plugins' codes are left alone. */
        const val REQUEST_BASE = 0x6b00
    }
}
