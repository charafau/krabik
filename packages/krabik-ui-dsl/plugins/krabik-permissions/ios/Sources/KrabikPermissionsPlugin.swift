import AVFoundation
import CoreLocation
import Photos
import UIKit
import UserNotifications

/// The iOS side of the permissions plugin.
final class KrabikPermissionsPlugin: NSObject, KrabikPlugin, KrabikPermissions.Permissions, CLLocationManagerDelegate {
    typealias Permission = KrabikPermissions.Permission
    typealias Status = KrabikPermissions.Status

    private let location = CLLocationManager()
    private var locationRequests: [KrabikResult<Status>] = []

    func onAttach(_ binding: KrabikPluginBinding) {
        location.delegate = self
        KrabikPermissions.setUp(binding, permissions: self)
    }

    func check(permission: Permission, result: KrabikResult<Status>) {
        status(permission, result.success)
    }

    func request(permission: Permission, result: KrabikResult<Status>) {
        status(permission) { [self] current in
            guard current == .denied else {
                result.success(current)
                return
            }
            switch permission {
            case .camera, .microphone:
                let media: AVMediaType = permission == .camera ? .video : .audio
                AVCaptureDevice.requestAccess(for: media) { granted in
                    result.success(granted ? .granted : .permanentlyDenied)
                }
            case .photos:
                PHPhotoLibrary.requestAuthorization(for: .readWrite) { status in
                    result.success(Self.photos(status))
                }
            case .notifications:
                UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .badge, .sound]) { granted, _ in
                    result.success(granted ? .granted : .permanentlyDenied)
                }
            case .location:
                DispatchQueue.main.async { [self] in
                    locationRequests.append(result)
                    location.requestWhenInUseAuthorization()
                }
            }
        }
    }

    func openSettings(result: KrabikResult<Void>) {
        DispatchQueue.main.async {
            if let url = URL(string: UIApplication.openSettingsURLString) {
                UIApplication.shared.open(url)
            }
            result.success(())
        }
    }

    func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        // Called once when the delegate is set, and again after the prompt.
        guard manager.authorizationStatus != .notDetermined else { return }
        let answer = Self.locationStatus(manager.authorizationStatus)
        let waiting = locationRequests
        locationRequests.removeAll()
        waiting.forEach { $0.success(answer) }
    }

    /// The Info.plist key iOS needs before it asks for `permission`.
    private static func usageKey(_ permission: Permission) -> String? {
        switch permission {
        case .camera: return "NSCameraUsageDescription"
        case .microphone: return "NSMicrophoneUsageDescription"
        case .location: return "NSLocationWhenInUseUsageDescription"
        case .photos: return "NSPhotoLibraryUsageDescription"
        case .notifications: return nil
        }
    }

    private func status(_ permission: Permission, _ answer: @escaping (Status) -> Void) {
        if let key = Self.usageKey(permission), Bundle.main.object(forInfoDictionaryKey: key) == nil {
            answer(.notDeclared)
            return
        }
        switch permission {
        case .camera, .microphone:
            let media: AVMediaType = permission == .camera ? .video : .audio
            answer(Self.capture(AVCaptureDevice.authorizationStatus(for: media)))
        case .photos:
            answer(Self.photos(PHPhotoLibrary.authorizationStatus(for: .readWrite)))
        case .location:
            answer(Self.locationStatus(location.authorizationStatus))
        case .notifications:
            UNUserNotificationCenter.current().getNotificationSettings { settings in
                switch settings.authorizationStatus {
                case .authorized, .provisional, .ephemeral: answer(.granted)
                case .denied: answer(.permanentlyDenied)
                case .notDetermined: answer(.denied)
                @unknown default: answer(.denied)
                }
            }
        }
    }

    private static func capture(_ status: AVAuthorizationStatus) -> Status {
        switch status {
        case .authorized: return .granted
        case .denied: return .permanentlyDenied
        case .restricted: return .restricted
        case .notDetermined: return .denied
        @unknown default: return .denied
        }
    }

    private static func photos(_ status: PHAuthorizationStatus) -> Status {
        switch status {
        case .authorized, .limited: return .granted
        case .denied: return .permanentlyDenied
        case .restricted: return .restricted
        case .notDetermined: return .denied
        @unknown default: return .denied
        }
    }

    private static func locationStatus(_ status: CLAuthorizationStatus) -> Status {
        switch status {
        case .authorizedAlways, .authorizedWhenInUse: return .granted
        case .denied: return .permanentlyDenied
        case .restricted: return .restricted
        case .notDetermined: return .denied
        @unknown default: return .denied
        }
    }
}
