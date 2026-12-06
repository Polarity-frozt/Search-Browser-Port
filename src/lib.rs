// search-rs - a minimal, Search-style browser for Windows, in Rust.
//
// The engine is whatever the platform ships, which is exactly the original's
// idea: on macOS and Linux wry hosts WebKit (WKWebView / WebKitGTK); on
// Windows WebKit does not exist, so wry hosts WebView2 (Chromium).
//
// The window is built of web views, as Search is built of WKWebViews: one
// for the column of tabs (the chrome) and one per tab for the page.

use std::cell::RefCell;
use std::rc::Rc;

use tao::{
    dpi::PhysicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy},
    window::WindowBuilder,
};
use wry::dpi::{PhysicalPosition, Position, Size};
use wry::{Rect, WebView, WebViewBuilder};

#[allow(dead_code)]
mod about;
#[allow(dead_code)]
mod address;
#[allow(dead_code)]
mod archive;
#[allow(dead_code)]
mod auto_scroll;
#[allow(dead_code)]
mod capture_sign;
#[allow(dead_code)]
mod clean_link;
#[allow(dead_code)]
mod closing;
#[allow(dead_code)]
mod composition_return;
#[allow(dead_code)]
mod curtain;
#[allow(dead_code)]
mod email_typo;
#[allow(dead_code)]
mod engine;
#[allow(dead_code)]
mod frame_zoom;
#[allow(dead_code)]
mod full_screen_title;
#[allow(dead_code)]
mod fuzzy;
#[allow(dead_code)]
mod handoff;
#[allow(dead_code)]
mod hot_key;
#[allow(dead_code)]
mod http_auth;
#[allow(dead_code)]
mod icloud_stand_in;
#[allow(dead_code)]
mod image_backdrop;
#[allow(dead_code)]
mod kept_scroll;
#[allow(dead_code)]
mod keyword;
#[allow(dead_code)]
mod load_turns;
#[allow(dead_code)]
mod local_text;
#[allow(dead_code)]
mod media_keys;
#[allow(dead_code)]
mod menu_images;
#[allow(dead_code)]
mod merge_hint;
#[allow(dead_code)]
mod pin_icon_home;
#[allow(dead_code)]
mod pins;
#[allow(dead_code)]
mod privacy;
#[allow(dead_code)]
mod registrable;
#[allow(dead_code)]
mod relaunch;
#[allow(dead_code)]
mod scrollbars;
#[allow(dead_code)]
mod secure_input;
#[allow(dead_code)]
mod session;
#[allow(dead_code)]
mod shield;
#[allow(dead_code)]
mod soundcloud_ads;
#[allow(dead_code)]
mod stuck;
#[allow(dead_code)]
mod substitutions;
#[allow(dead_code)]
mod sync_default;
#[allow(dead_code)]
mod tab_group;
#[allow(dead_code)]
mod tab_jumps;
#[allow(dead_code)]
mod tab_memory;
#[allow(dead_code)]
mod tab_shortcut_hint;
#[allow(dead_code)]
mod tidy_titles;
#[allow(dead_code)]
mod trim;
#[allow(dead_code)]
mod unread;
#[allow(dead_code)]
mod video_keys;
#[allow(dead_code)]
mod web_process;
#[allow(dead_code)]
mod window_corners;
#[allow(dead_code)]
mod window_title;

/// The width of the column of tabs.
const SIDE: f64 = 250.0;
/// The height of the address bar above the page.
const TOOLBAR: f64 = 40.0;

/// A tab's page before it goes anywhere: one field, ready to type in.
const START_PAGE: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<style>
<!--design-->
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; }
body { background: var(--ground); font-family: var(--font); color: var(--ink); display: grid; place-items: center; }
form { width: min(560px, 80vw); }
.hunt { padding: 13px 16px; font-size: 15px; }
</style>
</head>
<body>
<form id="go">
  <div class="hunt">
    <span class="hunt-icon">&#9906;</span>
    <input id="q" autofocus spellcheck="false" placeholder="Search or enter address" />
  </div>
</form>
<script>
  const q = document.getElementById('q');
  document.getElementById('go').addEventListener('submit', (e) => {
    e.preventDefault();
    const v = q.value.trim();
    if (!v) return;
    window.ipc.postMessage(v);
    q.value = '';
  });
  document.body.addEventListener('click', () => q.focus());
  setTimeout(() => q.focus(), 50);
</script>
</body>
</html>"#;

/// The address bar above the page: the tab's address, editable, Enter to go.
const TOOLBAR_PAGE: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<style>
<!--design-->
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; }
body { background: var(--frame); font-family: var(--font); display: flex; align-items: center; padding: 6px 10px; }
.bar { flex: 1; display: flex; align-items: center; gap: 8px; background: var(--ground); border: 1px solid var(--hairline); border-radius: 9px; padding: 6px 12px; }
.bar:focus-within { border-color: var(--muted); }
.mark { font-size: 11px; color: var(--muted); }
input { flex: 1; min-width: 0; border: none; outline: none; background: none; font: 13px var(--font); color: var(--ink); }
input::placeholder { color: var(--faint); }
@media (max-width: 640px) {
  .bar { padding: 9px 12px; }
  input { font-size: 16px; } /* no pinch-zoom on focus */
}
</style>
</head>
<body>
  <div class="bar">
    <span class="mark">&#9906;</span>
    <input id="address" spellcheck="false" autocomplete="off" placeholder="Search or enter address" />
  </div>
<script>
  const address = document.getElementById('address');
  window.setAddress = (text) => { if (document.activeElement !== address) address.value = text || ''; };
  address.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      const v = address.value.trim();
      if (v) window.ipc.postMessage(v);
      address.blur();
    } else if (e.key === 'Escape') {
      address.blur();
    }
    e.stopPropagation();
  });
  address.addEventListener('focus', () => address.select());
  // No title bar above it: the bar's empty room moves the window, and a
  // double-click there zooms it.
  document.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || e.target.closest('input, button')) return;
    window.ipc.postMessage('window:drag');
  });
  document.addEventListener('dblclick', (e) => {
    if (e.target.closest('input, button')) return;
    window.ipc.postMessage('window:maximize');
  });
</script>
</body>
</html>"#;

/// The column of tabs: the chrome.
const CHROME_PAGE: &str = r#"<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
<style>
<!--design-->
* { box-sizing: border-box; }
html, body { margin: 0; height: 100%; }
body { background: var(--frame); font-family: var(--font); color: var(--ink); }
.side { height: 100vh; display: flex; flex-direction: column; padding: 14px 10px 10px; font-size: 13px; }
.lights { display: flex; gap: 8px; padding: 4px 10px 16px; }
.light { width: 12px; height: 12px; border-radius: 50%; border: none; padding: 0; cursor: pointer; }
.light.close { background: #ff5f57; }
.light.min { background: #febc2e; }
.light.max { background: #28c840; }
.light:hover { filter: brightness(0.9); }
.tools { display: flex; gap: 8px; padding: 0 10px 20px; }
.tool { width: 30px; height: 30px; border-radius: 8px; border: none; background: var(--wash); color: var(--muted); font: 600 13px var(--font); display: grid; place-items: center; cursor: pointer; }
.tool:hover { background: var(--hairline); }
.rows { display: flex; flex-direction: column; gap: 2px; }
.row { display: flex; align-items: center; gap: 10px; padding: 6px 10px; border-radius: 8px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; cursor: pointer; }
.row:hover { background: var(--hover-a); }
.row.live { background: var(--wash); }
.row.dim { color: var(--faint); }
.mark { width: 16px; height: 16px; flex: none; border-radius: 4px; background: var(--wash); color: var(--muted); font-size: 9px; font-weight: 600; display: grid; place-items: center; }
.row.live .mark { background: var(--ground); }
.side-foot { margin-top: auto; padding: 8px 10px; color: var(--faint); font-size: 12px; line-height: 1; }
</style>
</head>
<body>
  <div class="side">
    <div class="lights">
      <button class="light close" data-win="close" title="Close"></button>
      <button class="light min" data-win="minimize" title="Minimize"></button>
      <button class="light max" data-win="maximize" title="Zoom"></button>
    </div>
    <div class="tools">
      <button class="tool" id="close" title="Close tab">X</button>
      <button class="tool" id="new" title="New tab">N</button>
      <button class="tool" id="fold" title="Address field">F</button>
      <button class="tool" id="seek" title="Address field">S</button>
    </div>
    <div class="rows" id="rows"></div>
    <div class="side-foot">&#9776;</div>
  </div>
<script>
  const rows = document.getElementById('rows');
  // The app draws the list from what the browser tells it.
  window.renderTabs = (tabs, active) => {
    rows.innerHTML = '';
    for (const tab of tabs) {
      const row = document.createElement('div');
      row.className = 'row' + (tab.id === active ? ' live' : '');
      const mark = document.createElement('span');
      mark.className = 'mark';
      mark.textContent = tab.title ? tab.title[0].toUpperCase() : '+';
      row.appendChild(mark);
      row.appendChild(document.createTextNode(tab.title || 'New tab'));
      row.addEventListener('click', () => window.ipc.postMessage('select:' + tab.id));
      rows.appendChild(row);
    }
    const fresh = document.createElement('div');
    fresh.className = 'row dim';
    const plus = document.createElement('span');
    plus.className = 'mark';
    plus.textContent = '+';
    fresh.appendChild(plus);
    fresh.appendChild(document.createTextNode('New tab'));
    fresh.addEventListener('click', () => window.ipc.postMessage('new'));
    rows.appendChild(fresh);
  };
  document.getElementById('new').addEventListener('click', () => window.ipc.postMessage('new'));
  document.getElementById('close').addEventListener('click', () => window.ipc.postMessage('close'));
  document.getElementById('fold').addEventListener('click', () => window.ipc.postMessage('omnibox'));
  document.getElementById('seek').addEventListener('click', () => window.ipc.postMessage('omnibox'));
  document.querySelectorAll('.light').forEach((b) => {
    b.addEventListener('click', () => window.ipc.postMessage('window:' + b.dataset.win));
  });
  // The window has no title bar of its own: its empty parts move it.
  document.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || e.target.closest('button, .row, input, a')) return;
    window.ipc.postMessage('window:drag');
  });
  window.renderTabs([{ id: 0, title: 'Search' }], 0);
</script>
</body>
</html>"#;

/// The address field on every page: Ctrl+L opens it, Enter goes (an address
/// or a search), Esc closes it. Injected as an initialization script.
const OMNIBOX_JS: &str = r#"
(function () {
  if (window.__searchRsOmnibox) return;
  window.__searchRsOmnibox = true;
  var box = null;
  function close() { if (box) { box.remove(); box = null; } }
  function open() {
    if (box) { box.querySelector('input').focus(); return; }
    box = document.createElement('div');
    box.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;width:min(680px,86vw);';
    var input = document.createElement('input');
    input.style.cssText = 'width:100%;padding:12px 16px;font:15px "Segoe UI",sans-serif;color:var(--ink, #e8e8ec);background:var(--ground, #17171c);border:1px solid var(--hairline, #3a3a46);border-radius:10px;outline:none;box-shadow:0 8px 30px rgba(0,0,0,.5);';
    input.placeholder = 'Search or enter address';
    input.addEventListener('keydown', function (e) {
      if (e.key === 'Enter') {
        var v = input.value.trim();
        if (v) { window.ipc.postMessage(v); close(); }
      } else if (e.key === 'Escape') {
        close();
      }
      e.stopPropagation();
    });
    box.appendChild(input);
    document.documentElement.appendChild(box);
    input.focus();
  }
  window.__searchRsOpen = open;
  window.addEventListener('keydown', function (e) {
    if ((e.ctrlKey || e.metaKey) && (e.key === 'l' || e.key === 'L')) {
      e.preventDefault();
      open();
    } else if (e.key === 'Escape') {
      close();
    }
  }, true);
})();
"#;

/// Every page tells the browser its title and address, so the column and the
/// bar can name it.
const PAGE_JS: &str = r#"
(function () {
  function tell() {
    try {
      window.ipc.postMessage('cmd:title:' + document.title);
      window.ipc.postMessage('cmd:url:' + location.href);
    } catch (e) {}
  }
  addEventListener('DOMContentLoaded', tell);
  addEventListener('load', tell);
  addEventListener('popstate', tell);
  addEventListener('hashchange', tell);
  document.addEventListener('DOMContentLoaded', function () {
    var title = document.querySelector('title');
    if (title && window.MutationObserver) {
      new MutationObserver(function () {
        try { window.ipc.postMessage('cmd:title:' + document.title); } catch (e) {}
      }).observe(title, { childList: true, characterData: true, subtree: true });
    }
  });
})();
"#;

/// The web layer: the ported design tokens and pieces.
fn ui_css() -> String {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut css = String::new();
    for name in ["ui/design.css", "ui/plate.css", "ui/hero.css"] {
        if let Ok(text) = std::fs::read_to_string(base.join(name)) {
            css.push_str(&text);
            css.push('\n');
        }
    }
    css
}

/// What to load for what was typed: an address (tracking cleaned, ported
/// CleanLink), or a search for words (ported Engine).
fn target_for(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let looks_like_url = text.contains("://") || (!text.contains(' ') && text.contains('.'));
    if looks_like_url {
        let url = if text.contains("://") {
            text.to_string()
        } else {
            format!("https://{}", text)
        };
        Some(clean_link::clean(&url))
    } else {
        engine::Engine::url_for(text, &engine::Engine::STANDARD.template(""))
    }
}

/// A JavaScript string literal for a message to a page.
fn js_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// What the web views ask the browser to do.
#[derive(Debug)]
enum Command {
    NewTab,
    Select(usize),
    Close,
    Omnibox,
    Navigate(usize, String),
    Title(usize, String),
    Url(usize, String),
    Window(WindowAction),
}

#[derive(Debug, Clone, Copy)]
enum WindowAction {
    Close,
    Minimize,
    Maximize,
    Drag,
}

/// The window's own controls come from the page now, so the corner rounding
/// the system gives a decorated window is asked for by hand (Windows 11).
#[cfg(target_os = "windows")]
fn round_corners(window: &tao::window::Window) {
    use tao::platform::windows::WindowExtWindows;

    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, value: *const std::ffi::c_void, size: u32) -> i32;
    }
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_ROUND: u32 = 2;
    let preference: u32 = DWMWCP_ROUND;
    unsafe {
        DwmSetWindowAttribute(
            window.hwnd(),
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &preference as *const u32 as *const _,
            std::mem::size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(target_os = "windows"))]
fn round_corners(_: &tao::window::Window) {}

#[derive(Debug, Clone, Copy)]
enum UserEvent {
    Queued,
}

type Queue = Rc<RefCell<Vec<Command>>>;

struct Tab {
    webview: WebView,
    title: String,
    url: String,
}

fn side_bounds(size: PhysicalSize<u32>, scale: f64) -> Rect {
    Rect {
        position: Position::Physical(PhysicalPosition::new(0, 0)),
        size: Size::Physical(wry::dpi::PhysicalSize::new((SIDE * scale) as u32, size.height)),
    }
}

fn toolbar_bounds(size: PhysicalSize<u32>, scale: f64) -> Rect {
    let side = (SIDE * scale) as u32;
    Rect {
        position: Position::Physical(PhysicalPosition::new(side as i32, 0)),
        size: Size::Physical(wry::dpi::PhysicalSize::new(
            size.width.saturating_sub(side),
            (TOOLBAR * scale) as u32,
        )),
    }
}

fn content_bounds(size: PhysicalSize<u32>, scale: f64) -> Rect {
    let side = (SIDE * scale) as u32;
    let top = (TOOLBAR * scale) as u32;
    Rect {
        position: Position::Physical(PhysicalPosition::new(side as i32, top as i32)),
        size: Size::Physical(wry::dpi::PhysicalSize::new(
            size.width.saturating_sub(side),
            size.height.saturating_sub(top),
        )),
    }
}

/// The handler a page's web view gets: title and address reports, and typed
/// addresses, tagged with the tab they came from.
fn page_handler(
    id: usize,
    queue: Queue,
    proxy: EventLoopProxy<UserEvent>,
) -> impl Fn(wry::http::Request<String>) + 'static {
    move |request: wry::http::Request<String>| {
        let body = request.body();
        let command = if let Some(title) = body.strip_prefix("cmd:title:") {
            Command::Title(id, title.to_string())
        } else if let Some(url) = body.strip_prefix("cmd:url:") {
            Command::Url(id, url.to_string())
        } else {
            Command::Navigate(id, body.to_string())
        };
        queue.borrow_mut().push(command);
        let _ = proxy.send_event(UserEvent::Queued);
    }
}

pub fn run() -> wry::Result<()> {
    let event_loop: EventLoop<UserEvent> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let window = WindowBuilder::new()
        .with_title("Search RS")
        .with_decorations(false)
        .with_inner_size(tao::dpi::LogicalSize::new(1100.0, 720.0))
        .build(&event_loop)
        .expect("failed to create window");
    round_corners(&window);

    let size = window.inner_size();
    let scale = window.scale_factor();
    let queue: Queue = Rc::new(RefCell::new(Vec::new()));

    let chrome = WebViewBuilder::new()
        .with_bounds(side_bounds(size, scale))
        .with_html(CHROME_PAGE.replace("<!--design-->", &ui_css()))
        .with_ipc_handler({
            let queue = queue.clone();
            let proxy = proxy.clone();
            move |request: wry::http::Request<String>| {
                let body = request.body();
                let command = if let Some(id) = body.strip_prefix("select:") {
                    Command::Select(id.parse().unwrap_or(0))
                } else if let Some(action) = body.strip_prefix("window:") {
                    match action {
                        "close" => Command::Window(WindowAction::Close),
                        "minimize" => Command::Window(WindowAction::Minimize),
                        "maximize" => Command::Window(WindowAction::Maximize),
                        "drag" => Command::Window(WindowAction::Drag),
                        _ => return,
                    }
                } else {
                    match body.as_str() {
                        "new" => Command::NewTab,
                        "close" => Command::Close,
                        "omnibox" => Command::Omnibox,
                        _ => return,
                    }
                };
                queue.borrow_mut().push(command);
                let _ = proxy.send_event(UserEvent::Queued);
            }
        })
        .build_as_child(&window)?;

    let toolbar = WebViewBuilder::new()
        .with_bounds(toolbar_bounds(size, scale))
        .with_html(TOOLBAR_PAGE.replace("<!--design-->", &ui_css()))
        .with_ipc_handler({
            let queue = queue.clone();
            let proxy = proxy.clone();
            move |request: wry::http::Request<String>| {
                let text = request.body().trim().to_string();
                if let Some(action) = text.strip_prefix("window:") {
                    let command = match action {
                        "close" => Command::Window(WindowAction::Close),
                        "minimize" => Command::Window(WindowAction::Minimize),
                        "maximize" => Command::Window(WindowAction::Maximize),
                        "drag" => Command::Window(WindowAction::Drag),
                        _ => return,
                    };
                    queue.borrow_mut().push(command);
                    let _ = proxy.send_event(UserEvent::Queued);
                    return;
                }
                if text.is_empty() {
                    return;
                }
                queue.borrow_mut().push(Command::Navigate(usize::MAX, text));
                let _ = proxy.send_event(UserEvent::Queued);
            }
        })
        .build_as_child(&window)?;

    let first = WebViewBuilder::new()
        .with_bounds(content_bounds(size, scale))
        .with_html(START_PAGE.replace("<!--design-->", &ui_css()))
        .with_initialization_script(OMNIBOX_JS)
        .with_initialization_script(PAGE_JS)
        .with_ipc_handler(page_handler(0, queue.clone(), proxy.clone()))
        .build_as_child(&window)?;

    let mut tabs: Vec<Option<Tab>> = vec![Some(Tab { webview: first, title: "Search".into(), url: String::new() })];
    let mut active = 0usize;
    if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
        let _ = tab.webview.focus();
    }

    fn render_chrome(chrome: &WebView, tabs: &[Option<Tab>], active: usize) {
        let listed: Vec<String> = tabs
            .iter()
            .enumerate()
            .filter_map(|(id, tab)| {
                tab.as_ref().map(|tab| {
                    format!(
                        "{{\"id\":{},\"title\":\"{}\"}}",
                        id,
                        tab.title.replace('\\', "\\\\").replace('"', "\\\"")
                    )
                })
            })
            .collect();
        let _ = chrome.evaluate_script(&format!(
            "window.renderTabs([{}], {});",
            listed.join(","),
            active
        ));
    }

    fn render_address(toolbar: &WebView, tabs: &[Option<Tab>], active: usize) {
        if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
            let _ = toolbar.evaluate_script(&format!("window.setAddress({});", js_string(&tab.url)));
        }
    }

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => *control_flow = ControlFlow::Exit,
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                let scale = window.scale_factor();
                let _ = chrome.set_bounds(side_bounds(size, scale));
                let _ = toolbar.set_bounds(toolbar_bounds(size, scale));
                for tab in tabs.iter().flatten() {
                    let _ = tab.webview.set_bounds(content_bounds(size, scale));
                }
            }
            Event::UserEvent(_) => {
                let commands: Vec<Command> = queue.borrow_mut().drain(..).collect();
                let size = window.inner_size();
                let scale = window.scale_factor();
                let mut address = false;
                for command in commands {
                    match command {
                        Command::NewTab => {
                            let id = tabs.len();
                            let made = WebViewBuilder::new()
                                .with_bounds(content_bounds(size, scale))
                                .with_html(START_PAGE.replace("<!--design-->", &ui_css()))
                                .with_initialization_script(OMNIBOX_JS)
                                .with_initialization_script(PAGE_JS)
                                .with_ipc_handler(page_handler(id, queue.clone(), proxy.clone()))
                                .build_as_child(&window);
                            if let Ok(webview) = made {
                                if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
                                    let _ = tab.webview.set_visible(false);
                                }
                                tabs.push(Some(Tab { webview, title: "New tab".into(), url: String::new() }));
                                active = tabs.len() - 1;
                                if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
                                    let _ = tab.webview.focus();
                                }
                                address = true;
                            }
                        }
                        Command::Select(id) => {
                            if id == active || tabs.get(id).and_then(Option::as_ref).is_none() {
                                continue;
                            }
                            if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
                                let _ = tab.webview.set_visible(false);
                            }
                            if let Some(tab) = tabs.get(id).and_then(Option::as_ref) {
                                let _ = tab.webview.set_visible(true);
                                let _ = tab.webview.focus();
                                active = id;
                                address = true;
                            }
                        }
                        Command::Close => {
                            if tabs.iter().flatten().count() <= 1 {
                                continue;
                            }
                            if let Some(slot) = tabs.get_mut(active) {
                                *slot = None;
                            }
                            active = tabs.iter().position(|t| t.is_some()).unwrap_or(0);
                            if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
                                let _ = tab.webview.set_visible(true);
                            }
                            address = true;
                        }
                        Command::Omnibox => {
                            if let Some(tab) = tabs.get(active).and_then(Option::as_ref) {
                                let _ = tab
                                    .webview
                                    .evaluate_script("window.__searchRsOpen && window.__searchRsOpen();");
                            }
                        }
                        Command::Navigate(id, text) => {
                            let id = if id == usize::MAX { active } else { id };
                            if let Some(target) = target_for(&text) {
                                if let Some(Some(tab)) = tabs.get_mut(id) {
                                    tab.url = target.clone();
                                    let _ = tab.webview.load_url(&target);
                                    if id == active {
                                        address = true;
                                    }
                                }
                            }
                        }
                        Command::Title(id, title) => {
                            if let Some(Some(tab)) = tabs.get_mut(id) {
                                let title = title.trim();
                                if !title.is_empty() {
                                    tab.title = title.to_string();
                                }
                            }
                        }
                        Command::Url(id, url) => {
                            if let Some(Some(tab)) = tabs.get_mut(id) {
                                tab.url = url;
                                if id == active {
                                    address = true;
                                }
                            }
                        }
                        Command::Window(action) => match action {
                            WindowAction::Close => *control_flow = ControlFlow::Exit,
                            WindowAction::Minimize => window.set_minimized(true),
                            WindowAction::Maximize => window.set_maximized(!window.is_maximized()),
                            WindowAction::Drag => {
                                let _ = window.drag_window();
                            }
                        },
                    }
                }
                render_chrome(&chrome, &tabs, active);
                if address {
                    render_address(&toolbar, &tabs, active);
                }
            }
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_become_a_search() {
        assert_eq!(
            target_for("hello world").as_deref(),
            Some("https://www.google.com/search?q=hello%20world")
        );
    }

    #[test]
    fn a_bare_host_becomes_https() {
        assert_eq!(target_for("example.com").as_deref(), Some("https://example.com"));
    }

    #[test]
    fn addresses_are_cleaned() {
        assert_eq!(
            target_for("https://example.com/?utm_source=x&k=1").as_deref(),
            Some("https://example.com/?k=1")
        );
    }

    #[test]
    fn empty_input_goes_nowhere() {
        assert_eq!(target_for("   "), None);
    }
}
#[allow(dead_code)]
mod dns_retry;
#[allow(dead_code)]
mod find;
#[allow(dead_code)]
mod key_layout;
#[allow(dead_code)]
mod selected_address;
#[allow(dead_code)]
mod site_location;
#[allow(dead_code)]
mod app_sites;
#[allow(dead_code)]
mod capture_choices;
#[allow(dead_code)]
mod column_carry;
#[allow(dead_code)]
mod loot;
#[allow(dead_code)]
mod pin_drop;
#[allow(dead_code)]
mod tab_offers;
#[allow(dead_code)]
mod tab_split;
#[allow(dead_code)]
mod dev_mode;
#[allow(dead_code)]
mod extension_redirect;
#[allow(dead_code)]
mod native_pip;
#[allow(dead_code)]
mod pointer_lock;
#[allow(dead_code)]
mod scripting;
#[allow(dead_code)]
mod store_relay;
#[allow(dead_code)]
mod wheel_glide;
#[allow(dead_code)]
mod extension_recovery;
#[allow(dead_code)]
mod full_screen_return;
#[allow(dead_code)]
mod me_card;
#[allow(dead_code)]
mod player;
#[allow(dead_code)]
mod update_notice;
#[allow(dead_code)]
mod column_menu;
#[allow(dead_code)]
mod home_grid;
#[allow(dead_code)]
mod page_drafts;
#[allow(dead_code)]
mod pdf_unclip;
#[allow(dead_code)]
mod perf_log;
#[allow(dead_code)]
mod sharing;
#[allow(dead_code)]
mod tab_lift;
#[allow(dead_code)]
mod address_commands;
#[allow(dead_code)]
mod hidden;
#[allow(dead_code)]
mod iphone_ask;
#[allow(dead_code)]
mod lights;
#[allow(dead_code)]
mod screenshots;
#[allow(dead_code)]
mod wheel_steps;
#[allow(dead_code)]
mod ai_sign_in;
#[allow(dead_code)]
mod apple_passwords_offer;
#[allow(dead_code)]
mod bench_seams;
#[allow(dead_code)]
mod extension_external;
#[allow(dead_code)]
mod pace_frames;
#[allow(dead_code)]
mod shield_settings;
#[allow(dead_code)]
mod address_line;
#[allow(dead_code)]
mod extension_optional_grants;
#[allow(dead_code)]
mod frame_rate;
#[allow(dead_code)]
mod move_picked;
#[allow(dead_code)]
mod page_questions;
#[allow(dead_code)]
mod status_line;
#[allow(dead_code)]
mod blocked_popups;
#[allow(dead_code)]
mod bookmarks_file;
#[allow(dead_code)]
mod pin_preview;
#[allow(dead_code)]
mod popup_gesture;
#[allow(dead_code)]
mod site_styles;
#[allow(dead_code)]
mod data_pages;
#[allow(dead_code)]
mod engine_suggest;
#[allow(dead_code)]
mod pin_folder_views;
#[allow(dead_code)]
mod popover_side;
#[allow(dead_code)]
mod safari_apps;
#[allow(dead_code)]
mod filter_rules;
#[allow(dead_code)]
mod site_search;
#[allow(dead_code)]
mod vault;
#[allow(dead_code)]
mod history;
#[allow(dead_code)]
mod bookmarks;
#[allow(dead_code)]
mod profiles;
#[allow(dead_code)]
mod key_combo;
#[allow(dead_code)]
mod proxy;
#[allow(dead_code)]
mod tab_groups;
#[allow(dead_code)]
mod twins;

/// Android: the activity starts the app, as wry's binding expects. The
/// binding macros expand to a block of items, so they run inside a function.
#[cfg(target_os = "android")]
mod android {
    #[no_mangle]
    fn _start_app() {
        bind();
        crate::run().expect("the app could not start");
    }

    fn bind() {
        tao::android_binding!(com_searchrs, app, WryActivity, wry::android_setup, _start_app);
        wry::android_binding!(com_searchrs, app);
    }
}
