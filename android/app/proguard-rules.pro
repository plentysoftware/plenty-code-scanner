# The classes Android or Rust find by name (the release build's R8 must keep them): plenty-shell's, and the
# manifest's own (the two widgets and the tile).
-keep class org.plentysoftware.shell.** { *; }
-keep class org.plentysoftware.codescanner.** { *; }
-keepclasseswithmembernames class * { native <methods>; }
-dontwarn androidx.activity.result.contract.ActivityResultContract
