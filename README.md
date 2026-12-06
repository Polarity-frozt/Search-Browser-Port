# search-rs

A minimal, Search-style browser, written in Rust.

Inspired by [Search](https://github.com/driceroland/Search) for macOS (Office Commun),
which is tiny because it uses the WebKit engine macOS already ships.

## The same idea, on every platform

The engine is whatever the platform ships, hosted with
[wry](https://github.com/tauri-apps/wry):

```
tao (window)  ->  wry  ->  WebKit (macOS / Linux)  or  WebView2 (Windows)  or  Android WebView
```

## What is here

- A working browser shell: window, sidebar of tabs, toolbar address bar, per-tab web views
- 116 Swift files of the original ported to Rust, module by module, 484 tests
  (see [PORTING.md](PORTING.md))
- The web layer: the original's design tokens and pieces as CSS (`ui/`)

## Build

Requires Rust (GNU or MSVC toolchain). On Windows: the WebView2 runtime ships with Windows 11.

```
cargo build --release
```

The exe lands in `target\release\search-rs.exe`. On the GNU toolchain, copy
`WebView2Loader.dll` beside it (see `build.ps1`).

## Android

Requires JDK 17, the Android SDK (platform 36, build-tools 36), NDK 27 and the
`aarch64-linux-android` Rust target.

```
$env:WRY_ANDROID_PACKAGE = "com.searchrs.app"
$env:WRY_ANDROID_LIBRARY = "search_rs"
$env:WRY_ANDROID_KOTLIN_FILES_OUT_DIR = "android/app/src/main/kotlin/com/searchrs/app"
cargo build --target aarch64-linux-android --release --lib
# copy the .so into android/app/src/main/jniLibs/arm64-v8a/
cd android; gradle assembleDebug
```

The APK lands in `android/app/build/outputs/apk/debug/app-debug.apk`.

## Credit

A Rust port of [Search](https://github.com/driceroland/Search) by
[Office Commun](https://officecommun.com) - a small, fast browser for the
Mac. The original is MIT licensed (see LICENSE); this port keeps its
architecture and ported its logic module by module (see PORTING.md).
"Search" and its app icon are Office Commun's marks - this port uses
neither, and is not affiliated with them.
