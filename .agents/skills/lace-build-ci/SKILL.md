---
name: lace-build-ci
description: Use when building, signing, releasing, or installing the Lace Keyboard APK, when editing GitHub Actions or Gradle files, or when a CI build or APK update fails.
---

# Lace build and CI

The user develops on an Android phone in Termux. There is no Java, Gradle, Android SDK, or `adb` on the device. **Do not try to build the APK locally or install those tools.** GitHub Actions builds it.

## What runs where

| Task | Where |
| --- | --- |
| `cargo fmt`, `cargo clippy`, and `cargo test` for the workspace | Termux and CI |
| Kotlin compilation and tests, APK | CI only |

Always run the local checks before pushing. A CI round trip is much slower.

## Versions

Checked in December 2026. Look up compatibility before changing any of them.

| Tool | Version | Note |
| --- | --- | --- |
| Android Gradle plugin | 9.5.3 | Includes Kotlin support |
| Gradle | 9.6.0 | Minimum for AGP 9.5 |
| JDK | 17 | Minimum for AGP 9.5 |
| NDK | 29.0.14206865 | Preinstalled on `ubuntu-24.04` |
| `cargo-ndk` | 4.1.2 | |
| `jni` | 0.22 | |

- **Do not apply `org.jetbrains.kotlin.android`.** AGP 9 compiles Kotlin itself.
- **Set the NDK explicitly.** The runner defaults to NDK 27, while 16 KB page support is on by default from NDK 28.
- There is no Gradle wrapper, because generating one needs Java. CI installs the version given in `gradle-version`.

## Workflow

[`.github/workflows/build.yml`](../../../.github/workflows/build.yml) checks the Rust and Kotlin code, builds and signs the APK, then checks its contents. It fails if the APK requests any permission.

Commit `Cargo.lock`. Ignore `target/`, `build/`, `.gradle/`, `app/src/main/jniLibs/`, and `*.p12`.

## Signing

Android only installs an update signed with the same key as the installed app. Each CI runner would otherwise create its own debug key, and the user would have to uninstall before every update. A stable key is already set up: `~/lace-signing/` on the phone holds `lace.p12` and `password.txt`, and the repository has the secrets `LACE_KEYSTORE_B64` and `LACE_KEYSTORE_PASSWORD`. **Never replace it**, and never copy it into the repository.

For a fork that needs its own key: `keytool` needs Java, so use OpenSSL. **Ask the user before creating keys or setting repository secrets.**

```sh
cd "$HOME"
umask 077
read -rs "PASS?New keystore password: "; export PASS
openssl req -x509 -newkey rsa:4096 -sha256 -days 10000 -nodes \
  -subj "/CN=Lace Keyboard" -keyout lace.key -out lace.crt
openssl pkcs12 -export -name lace -inkey lace.key -in lace.crt \
  -out lace.p12 -passout env:PASS
base64 -w0 lace.p12 | gh secret set LACE_KEYSTORE_B64 --repo theaeltra/Lace-Keyboard
printf %s "$PASS" | gh secret set LACE_KEYSTORE_PASSWORD --repo theaeltra/Lace-Keyboard
rm lace.key lace.crt
unset PASS
```

The `read` line uses zsh syntax. Tell the user to back up `lace.p12` and its password somewhere private: GitHub secrets cannot be read back, and losing the key means uninstalling the app to update it.

In `app/build.gradle.kts`, read the values from the environment:

```kotlin
val keystorePath: String? = System.getenv("LACE_KEYSTORE")

android {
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
```

Without the secrets, as in pull requests from forks, the build produces `app-release-unsigned.apk`. That file cannot be installed.

Increase `versionCode` for each installable build, for example from `GITHUB_RUN_NUMBER`. Android rejects downgrades.

## Release

Only release when the user asks. The version name comes from the tag; builds without a tag are named `dev-<run number>`.

1. Set `version` in `Cargo.toml` to the new version, update `Cargo.lock`, push to `main`, and wait for the build to pass.
2. Push an annotated tag such as `v0.2.0`. This starts another build.
3. Download that build's APK. Check the version name, the certificate, and that it has no permissions.
4. Publish it:

   ```sh
   gh release create v0.2.0 --verify-tag --title "Lace Keyboard 0.2.0" --notes-file notes.md lace-keyboard-0.2.0.apk
   ```

## Install on the phone

```sh
gh run watch
gh run download --name lace-apk --dir ~/lace-apk
termux-open ~/lace-apk/app-release.apk
```

Android may ask the user to allow Termux to install apps. The first time, they must also enable LaceKey in the system keyboard settings and select it.

Warn the user to keep another keyboard installed. If Lace crashes, they need it to type in Termux.

## When something fails

| Symptom | Check |
| --- | --- |
| CI failed | `gh run view --log-failed`; fix the first error |
| "App not installed" | Different signing key, lower `versionCode`, or an unsigned APK |
| `UnsatisfiedLinkError` | `unzip -l app-release.apk` should list `lib/arm64-v8a/liblace_jni.so`; then compare native method names |
| Kotlin plugin error | Remove `org.jetbrains.kotlin.android` |
| NDK not found | Compare `NDK_VERSION` with the runner image's installed versions |

Do not push, create releases, or change repository secrets unless the user asks.
