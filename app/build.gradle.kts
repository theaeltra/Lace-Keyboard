plugins {
    id("com.android.application") version "9.5.3"
}

val buildNumber = System.getenv("GITHUB_RUN_NUMBER")?.toInt() ?: 1
val releaseTag: String? = System.getenv("GITHUB_REF_NAME").takeIf { System.getenv("GITHUB_REF_TYPE") == "tag" }
val keystorePath: String? = System.getenv("LACE_KEYSTORE")

android {
    namespace = "io.github.theaeltra.lace"
    compileSdk = 36
    ndkVersion = "29.0.14206865"

    defaultConfig {
        applicationId = "io.github.theaeltra.lace"
        minSdk = 26
        targetSdk = 36
        versionCode = buildNumber
        versionName = releaseTag?.removePrefix("v") ?: "dev-$buildNumber"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    signingConfigs {
        if (keystorePath != null) {
            create("release") {
                storeFile = file(keystorePath)
                storeType = "PKCS12"
                storePassword = System.getenv("LACE_KEYSTORE_PASSWORD")
                keyAlias = "lace"
                keyPassword = System.getenv("LACE_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("release")
        }
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
    // Android's own org.json is only a stub in local tests.
    testImplementation("org.json:json:20250517")
}

abstract class CopyLayout : DefaultTask() {
    @get:InputFile
    @get:PathSensitive(PathSensitivity.NONE)
    abstract val layout: RegularFileProperty

    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty

    @TaskAction
    fun copy() {
        layout.get().asFile.copyTo(outputDirectory.get().file("layout.json").asFile, overwrite = true)
    }
}

val copyLayout = tasks.register<CopyLayout>("copyLayout") {
    layout = rootProject.layout.projectDirectory.file("design/layout.json")
}

androidComponents {
    onVariants { variant ->
        variant.sources.assets?.addGeneratedSourceDirectory(copyLayout, CopyLayout::outputDirectory)
    }
}
