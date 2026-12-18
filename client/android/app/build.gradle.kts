plugins {
    id("com.android.application")
    // The Flutter Gradle Plugin must be applied after the Android and Kotlin Gradle plugins.
    id("dev.flutter.flutter-gradle-plugin")
}

// CI sets these to sign releases with the release key (a PKCS12 file, whose one password
// guards both the file and the key); a local release build falls back to the debug key.
val releaseKeystore: String? = System.getenv("AIO_ANDROID_KEYSTORE")

fun requiredEnvironment(name: String): String =
    requireNotNull(System.getenv(name)) { "AIO_ANDROID_KEYSTORE is set, so $name must be set too" }

android {
    namespace = "local.aio.aio_client"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "local.aio.aio_client"
        // You can update the following values to match your application needs.
        // For more information, see: https://flutter.dev/to/review-gradle-config.
        // flutter_secure_storage 11.2.0 needs 24; set here so another Flutter default cannot lower it.
        minSdk = 24
        targetSdk = flutter.targetSdkVersion
        // Uses the version code from pubspec.yaml. When using split APKs, 1000 * ABI_VERSION
        // is added automatically by Flutter. (https://developer.android.com/studio/build/configure-apk-splits#configure-APK-versions)
        // You can force using the value of versionCode by specifying the `-P force-version-code-ignoring-abi=true`
        // flag during build.
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    signingConfigs {
        releaseKeystore?.let { keystorePath ->
            create("release") {
                storeFile = file(keystorePath)
                storePassword = requiredEnvironment("AIO_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = requiredEnvironment("AIO_ANDROID_KEY_ALIAS")
                keyPassword = requiredEnvironment("AIO_ANDROID_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.getByName(if (releaseKeystore != null) "release" else "debug")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
