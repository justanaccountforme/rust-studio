# Rusty Studio

Fast, lightweight Android development shell written in Rust (egui/eframe). Not a clone of Android Studio — just a fast-launching companion for build → deploy → logcat workflows.

## Features

- **File explorer** — lazy tree with `.git/.idea/.gradle/build` filtering
- **Fuzzy file finder** — `Ctrl+P`
- **Internal editor** — open/save/tabs, `Ctrl+S`
- **Build** — `gradlew assembleDebug` with streaming output
- **ADB** — device list, `adb install -r`, `adb logcat`
- **Doctor** — `rust-studio doctor` checks SDK, adb, Java 17+

## Requirements

- Android SDK (`ANDROID_HOME` / `ANDROID_SDK_ROOT`)
- Java 17+ (use Android Studio's bundled JBR)
- `adb` in `%ANDROID_HOME%\platform-tools\adb.exe`

## Quick Start

```powershell
# Set environment (first time only)
setx ANDROID_HOME "C:\Users\Serhat\AppData\Local\Android\Sdk"
setx JAVA_HOME "C:\Program Files\Android\Android Studio\jbr"

# Check environment
rust-studio doctor

# Run
rust-studio.exe
```

Then `Ctrl+O` to open your Android project folder, Build → Deploy → Logcat from the right panel.

## Build from Source

```powershell
cargo build --release
```

Output: `target/release/rust-studio.exe`

## License

MIT — see [LICENSE](LICENSE).
