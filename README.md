# search-rs

A minimal, Search-style browser for Windows, written in Rust.

Inspired by [Search](https://github.com/driceroland/Search) for macOS (Office Commun),
which is tiny because it uses the WebKit engine macOS already ships.

## The same idea, on Windows

Windows already ships a browser engine too: **WebView2** (Chromium, kept up to date
by Windows). search-rs hosts it with [wry](https://github.com/tauri-apps/wry) instead
of bundling its own engine, so the app itself stays tiny and starts instantly.

```
tao (window)  ->  wry  ->  WebView2 runtime
```

## Status

- [x] Window + WebView2 host
- [x] Minimal start page with one field (address or search)
- [x] IPC-based navigation
- [ ] Tabs
- [ ] Back/forward/reload toolbar
- [ ] Ad blocker (WebView2 WebResourceRequested filter)
- [ ] Bookmarks / history
- [ ] Session restore
- [ ] Dark theme UI

## Build

Requires Rust (GNU or MSVC toolchain) and the WebView2 runtime (ships with Windows 11).

```
.\build.ps1          # builds and copies WebView2Loader.dll next to the exe
```

or manually:

```
cargo build --release
# then copy target\release\build\webview2-com-sys\*\out\x64\WebView2Loader.dll to target\release\
```

## License

MIT

## Credit

A Rust port of [Search](https://github.com/driceroland/Search) by
[Office Commun](https://officecommun.com) - a small, fast browser for the
Mac. The original is MIT licensed (see LICENSE); this port keeps its
architecture and ported its logic module by module (see PORTING.md).
"Search" and its app icon are Office Commun's marks - this port uses
neither, and is not affiliated with them.
