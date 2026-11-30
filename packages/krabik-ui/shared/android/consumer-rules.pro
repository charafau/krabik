# Keep rules that travel with the library into every app that uses it.
#
# Rust reaches this package through JNI by name: it looks up classes
# (`dev/krabik/ui/KrabikSwitch`), their constructors and methods
# (`setCheckedSilently`, `(Z)V`), and the JVM looks up the `external`
# functions of RustRootView by their mangled names. R8 cannot see any of
# those uses, so without these rules it would rename or remove them and the
# app would stop at launch with "the Rust session could not be created".
#
# The package is small and nearly all of it is called from Rust, so it is
# kept whole.
-keep class dev.krabik.ui.** { *; }

# Rust measures a Material 3 switch, the class KrabikSwitch extends, by
# building one from its name through JNI.
-keep class com.google.android.material.materialswitch.MaterialSwitch {
    <init>(android.content.Context);
}

# `external` functions, in this package or in an app's own classes.
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}

# The registrant `krabik plugin sync` generates is found by name, and the
# plugins it lists are created from it.
-keep class dev.krabik.generated.** { *; }
-keep class * implements dev.krabik.ui.KrabikPlugin { *; }

# Plugins' generated bridges, data classes and enums: Rust calls the
# bridges' static methods, builds the data classes through their
# constructors, reads their fields, and reads enum constants, all by name.
-keep @dev.krabik.ui.KrabikNative class * { *; }
-keepclassmembers @dev.krabik.ui.KrabikNative enum * { *; }
