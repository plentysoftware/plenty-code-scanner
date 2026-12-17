# screens-rust-small-phone: success

- commit: 990231797c92bf1cce46b3bbe836e437f7183d53
- ref: rust
- run: https://github.com/plentysoftware/plenty-code-scanner/actions/runs/49949956400
- time: 2026-12-17T01:47:22Z

## Errors
```
```
## End of the log
```
Note: /home/runner/work/plenty-code-scanner/plenty-code-scanner/plenty-core/crates/plenty-shell/android-camera/src/main/java/org/plentysoftware/shell/camera/PlentyCamera.java uses or overrides a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:bundleLibCompileToJarDebug
> Task :app:compressDebugAssets
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-camera:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell-camera:bundleLibRuntimeToDirDebug
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :shell-camera:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeLibDexDebug
> Task :shell-camera:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-code-scanner/plenty-code-scanner/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:81:9-82:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:81 to replace other declarations but no other declaration present

> Task :shell-camera:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/main/AndroidManifest.xml:30:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.POST_NOTIFICATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.RECORD_AUDIO was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.ACCESS_FINE_LOCATION was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.ACCESS_COARSE_LOCATION was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.READ_CONTACTS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-code-scanner/plenty-code-scanner/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :app:processDebugManifestForPackage
> Task :shell-camera:mapDebugSourceSetPaths
> Task :shell:compileDebugLibraryResources
> Task :shell-camera:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :app:mergeExtDexDebug
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :shell-camera:mergeDebugJniLibFolders
> Task :shell-camera:mergeDebugNativeLibs NO-SOURCE
> Task :shell-camera:copyDebugJniLibsProjectOnly
> Task :app:processDebugResources
> Task :app:validateSigningDebug
> Task :app:dexBuilderDebug
> Task :app:mergeProjectDexDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:checkDebugAarMetadata
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :app:mergeDebugNativeLibs
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libimage_processing_util_jni.so, libplenty_code_scanner.so, libsurface_util_jni.so. Run with --info option to learn more.

> Task :shell:mergeDebugConsumerProguardFiles
> Task :shell:prepareDebugArtProfile
> Task :shell:mergeDebugJavaResource
> Task :shell:prepareLintJarForPublish
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :shell-camera:stripDebugDebugSymbols NO-SOURCE
> Task :shell-camera:extractDebugAnnotations
> Task :shell-camera:checkDebugAarMetadata
> Task :shell-camera:copyDebugJniLibsProjectAndLocalJars
> Task :shell-camera:extractDeepLinksForAarDebug
> Task :shell-camera:mergeDebugGeneratedProguardFiles
> Task :shell-camera:mergeDebugConsumerProguardFiles
> Task :shell-camera:prepareDebugArtProfile
> Task :shell-camera:prepareLintJarForPublish
> Task :shell-camera:mergeDebugJavaResource
> Task :app:packageDebug
> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
> Task :shell-camera:syncDebugLibJars
> Task :shell-camera:bundleDebugAar
> Task :shell-camera:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_5-1797470696251.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-code-scanner/plenty-code-scanner/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 23s
91 actionable tasks: 91 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
made-up person seeded and screenshots allowed (files/rust: 2 files)
77 screenshots, 0 problems: out/report.md
```
