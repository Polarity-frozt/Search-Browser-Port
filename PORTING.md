# PORTING: Search (Swift/macOS) -> search-rs (Rust/Windows)

Original: https://github.com/driceroland/Search - ~300 Swift files, ~42k lines.
A "recompile" is impossible: Swift can't be compiled as Rust. This is a
module-by-module rewrite against Windows APIs, keeping the original's
architecture and behaviour.

## Platform mapping

| macOS (Search)              | Windows (search-rs)                          |
|-----------------------------|----------------------------------------------|
| WKWebView (system WebKit)   | WebView2 (system Chromium) via `wry`          |
| SwiftUI / AppKit           | Web UI layer (HTML/CSS/JS) + `wry` + `tao`    |
| WKContentRuleList (Shield)  | WebView2 WebResourceRequested + CSS injection |
| macOS Keychain (Vault)      | Windows Credential Manager (DPAPI)            |
| iCloud Sync                 | none (out of scope)                          |
| NSUserDefaults (Prefs)      | JSON config in %APPDATA%\search-rs           |
| Keychain / passkeys         | Windows Hello / Credential Manager (later)    |

## Module order (core first)

1. `shield.rs`    <- Shield.swift + FilterRules.swift       [started]
2. `curtain.rs`   <- Curtain.swift (hidden elements)        [started]
3. `tab.rs`       <- Tab.swift (lazy webview per tab)       [todo]
4. `session.rs`   <- Session.swift (restore)                [todo]
5. `browser.rs`   <- Browser.swift (state, navigation)      [todo]
6. `omnibox.rs`   <- Omnibox.swift + Address.swift          [todo]
7. `bookmarks.rs` <- Bookmarks.swift                        [todo]
8. `history.rs`   <- History.swift                          [todo]
9. `vault.rs`     <- Vault.swift + Passwords.swift          [todo]
10. `design.rs`   <- Design.swift (themes)                  [todo]

## Status

- [x] Project skeleton, WebView2 host, start page
- [x] Shield: domain lists, network filter generation, per-site pause logic
- [x] Curtain: per-site hidden selectors, stylesheet build, peek
- [x] Registrable: registrable domain / same-site
- [x] CleanLink: tracking-parameter stripping
- [x] EmailTypo: Damerau-Levenshtein suggestions
- [x] Trim: working-set trim policy (Windows FFI)
- [x] Engine: search engines, templates, URL building
- [x] Fuzzy: typo-tolerant word matching
- [x] DateOrder: not needed (Rust `PartialOrd` already provides it)
- [x] Search wired into the app: start page + Ctrl+L omnibox on every page
- [x] Keyword: keyword shortcuts ("yt cats")
- [x] Substitution: data model ported; WebKit switch is a documented stub (WebView2 exposes none)
- [x] TabGroup, TabShortcutHint, MenuImages, WebProcess, ImageBackdrop, LocalText, WindowTitle, Relaunch, About, ICloudStandIn
- [x] Session (model + fresh), Pins (pure list functions), Archive, SyncDefault, Handoff (address rules)
- [x] Address, Privacy (HTTPS-first rules), MediaKeys (keeper), TidyTitles (text logic), Unread
- [x] Closing (retire rules), HotKey (modifier math), LoadTurns (concurrency limit), AutoScroll (speed curve), PinIconHome (go-home rules)
- [x] MergeHint, Stuck, CaptureSign, SecureInput, HTTPAuthentication
- [x] TabJumps, SoundCloudAds, VideoKeys, TabMemory, Scrollbars
- [x] FrameZoom, CompositionReturn, KeptScroll, FullScreenTitle, WindowCorners
- [x] **Milestone: 50 Swift files ported**
- [x] GoToSelection (SelectedAddress), KeyLayout, Find, DNSRetry (policy), SiteLocation (status flow)
- [x] TabSplit, PinDrop, AppSites, CaptureChoices, Loot, TabOffers, ColumnCarry
- [x] ExtensionRedirectPolicy, WheelGlide (spring), DevMode, PointerLock, StoreRelay, NativePiP, Scripting
- [x] UpdateNotice, FullScreenReturn (window rules), Player (state), ExtensionWorkerRecovery (bookkeeping), MeCard (national)
- [x] ColumnMenu (clipboard rule), PageDrafts (field rule), HomeGrid (height), Sharing (anchor), PDFUnclip (box picker), TabLift (geometry), PerfLog (bookkeeping)
- [x] WheelSteps, Screenshots (file rules), AddressCommands (matching), IPhoneAsk (state), Hidden (geometry), Lights (spacing rule)
- [x] ExtensionExternal, PaceFrames (helpers), ShieldSettings (add rules), BenchSeams (overrides), AISignIn (callback rules), ApplePasswordsOffer
- [x] AddressLine (settings types), StatusLine (corner), MovePicked (undo order), PageQuestions (wording), FrameRate (FastPages), ExtensionOptionalGrants (store)
- [x] BookmarksFile (parser + writer), BlockedPopups (rules), PinPreview (unread glance), SiteStyles (escaping, editor rules), PopupGesture (message reading)
- [x] EngineSuggest (sendable/secret rules), SafariApps (name matching), PopoverSide (geometry), DataPages (type rules), PinFolderViews (metrics)
- [x] FilterRules: the full ABP syntax converter (options, domains, exceptions, cosmetics, regex subset, chunking)
- [x] Vault (host/site rules), SiteSearch (template shape + site matching)
- [x] History (identity, page text, frecency, pruning, fit, site counts)
- [x] Bookmarks (model, tree walks, matching, field ranking)
- [x] Profiles (list rules: Personal's place, add, rename, move, rehome)
- [x] KeyCombo (shortcut model, display, switcher, reserved and browser-only keys)
- [ ] Hidden: needs the UI layer first
- [ ] Tabs and session restore
- [ ] Ad block wired into WebView2 request filtering
