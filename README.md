# Mystify TV Probe

A first compatibility experiment for bringing Mystify's rendering technology to Android TV.

This is deliberately **not a Mystify port**. It is a small Rust application that tests the same core technology stack on an Android TV target:

| Layer | Library |
| --- | --- |
| Window and input events | winit 0.30.13 |
| GPU rendering and WGSL | wgpu 30.0.2 |
| Text shaping and rasterization | cosmic-text 0.19.0 |
| Local HTTP request | reqwest 0.12.28 |
| Async request runtime | Tokio 1.54.2 |

These versions match the corresponding packages in the Mystify repository's lockfile when this probe was created.

## Why not depend on rust-glass directly yet?

Mystify uses its vendored `rust-glass` framework, but its current window host creates its own desktop event loop and owns desktop-oriented integration such as clipboard handling. The purpose of this first experiment is to isolate the lower-level wgpu/winit/text stack and establish an Android NativeActivity host.

If this works on the target TV, the next engineering step is to adapt the `rust-glass` host rather than reimplement the entire UI.

## What the probe does

- Creates a Vulkan-backed wgpu surface.
- Draws a fullscreen GPU scene with a glass-like panel and buttons using WGSL.
- Shapes and rasterizes readable 10-foot UI text with cosmic-text.
- Reads Android TV remote key events through winit.
- Fetches a JSON response from a local HTTP API without blocking the rendering/event thread.
- Shows the selected GPU adapter in a small diagnostics view.

Remote controls:

| Remote key | Action |
| --- | --- |
| Left / Up | Select Refresh local API |
| Right / Down | Select GPU details |
| OK / Enter | Activate selected action |
| Back / Escape | Exit the probe |

## Run on desktop first

Rust 1.90 or newer is required.

Start the local API in a second terminal:

```bash
python3 tools/local_api.py --host 0.0.0.0 --port 3000
```

Then run the application:

```bash
cargo run
```

Desktop builds default to `http://127.0.0.1:3000/hello`. Android Emulator builds default to `http://10.0.2.2:3000/hello`.

## Build an Android TV APK

### Requirements

- Android SDK Platform 35 and Build Tools 35.
- Android NDK 27.2.12479018 (or a compatible NDK).
- JDK 17 and Gradle 8.11.1 or newer compatible with the Android Gradle Plugin configured here.
- Rust 1.90+, the `aarch64-linux-android` target, and `cargo-ndk`.

Install the Rust target and helper:

```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
```

Set your Android SDK/NDK environment variables, then build the native library:

```bash
export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.2.12479018"
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release --lib
```

Build the APK:

```bash
gradle -p android :app:assembleDebug
```

The APK will be at:

```text
android/app/build/outputs/apk/debug/app-debug.apk
```

Install on a connected TV or Android TV device with USB debugging enabled:

```bash
adb install -r android/app/build/outputs/apk/debug/app-debug.apk
adb shell monkey -p dev.sief.mystifytvprobe 1
```

### Point a physical TV at your computer's local API

The emulator address `10.0.2.2` does **not** refer to your computer when running on a physical television.

Find your computer's LAN address, for example `192.168.1.20`. Keep the API server listening on `0.0.0.0:3000`, allow TCP port 3000 through your development firewall, then build with the TV-reachable URL:

```bash
MYSTIFY_TV_PROBE_API_URL=http://192.168.1.20:3000/hello \
  cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release --lib
gradle -p android :app:assembleDebug
```

The Android manifest permits cleartext HTTP for this development probe only. Do not carry that setting into a production application; use HTTPS there.

## CI

The Android workflow formats the Rust sources, runs unit tests, compiles the Android native library for `arm64-v8a`, assembles a debug APK and uploads it as a workflow artifact.

## CI and releases

Pull requests are checked with the Android build workflow. Stable releases are published from semantic-version tags after the tag commit is merged into main. The release workflow produces a signed ARM64 APK for sideloading, an Android App Bundle for store distribution, and SHA-256 checksums. See [the release guide](docs/releasing.md) before creating the first release.

## Current limitations

- This is an initial compatibility probe, not a release-ready Android TV application.
- The real Xiaomi TV hardware has not yet been tested. A successful CI build only proves compilation and packaging.
- The UI uses a simple GPU scene and a CPU-rasterized text texture. It is not the complete rust-glass renderer.
- The remote key mapping is intentionally small and may need adjustment for the Xiaomi remote's Android key events.
- The app uses development-only cleartext HTTP for the local API test.
- Background playback, Spotify authentication, audio focus, media sessions, persistence and app-store distribution are out of scope.

## Next milestone

Get the APK running on the physical TV and record:

1. Whether the NativeActivity starts and resumes correctly.
2. The reported GPU adapter and backend.
3. Whether the WGSL scene and text render correctly.
4. Whether all D-pad / OK / Back inputs are received.
5. Whether the TV can reach the local API on the LAN.
6. Memory use and frame stability after several minutes and after returning from Android Home.
