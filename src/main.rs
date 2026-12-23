// Madify Linux — lightweight Rust browser (GTK3 + WebKitGTK, no crates)
// Inspired by https://getmadify.github.io/ (Windows/Rust/WebView2).
// Linux equivalent: Rust shell + system WebKitGTK engine.
#![allow(non_camel_case_types, dead_code)]
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_ulong, c_void};
use std::ptr;

type GtkWidget = c_void;
type GCallback = Option<unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>;

extern "C" {
    fn gtk_init(argc: *mut c_int, argv: *mut *mut *mut c_char);
    fn gtk_main();
    fn gtk_main_quit();
    fn gtk_window_new(t: c_int) -> *mut GtkWidget;
    fn gtk_window_set_title(w: *mut GtkWidget, s: *const c_char);
    fn gtk_window_set_default_size(w: *mut GtkWidget, a: c_int, b: c_int);
    fn gtk_box_new(o: c_int, spacing: c_int) -> *mut GtkWidget;
    fn gtk_container_add(c: *mut GtkWidget, w: *mut GtkWidget);
    fn gtk_box_pack_start(b: *mut GtkWidget, w: *mut GtkWidget, expand: c_int, fill: c_int, pad: c_uint);
    fn gtk_button_new_with_label(s: *const c_char) -> *mut GtkWidget;
    fn gtk_entry_new() -> *mut GtkWidget;
    fn gtk_entry_set_text(e: *mut GtkWidget, s: *const c_char);
    fn gtk_entry_get_text(e: *mut GtkWidget) -> *const c_char;
    fn gtk_entry_set_placeholder_text(e: *mut GtkWidget, s: *const c_char);
    fn gtk_label_new(s: *const c_char) -> *mut GtkWidget;
    fn gtk_label_set_text(l: *mut GtkWidget, s: *const c_char);
    fn gtk_notebook_new() -> *mut GtkWidget;
    fn gtk_notebook_append_page(n: *mut GtkWidget, child: *mut GtkWidget, label: *mut GtkWidget) -> c_int;
    fn gtk_notebook_set_current_page(n: *mut GtkWidget, i: c_int);
    fn gtk_notebook_get_current_page(n: *mut GtkWidget) -> c_int;
    fn gtk_notebook_get_nth_page(n: *mut GtkWidget, i: c_int) -> *mut GtkWidget;
    fn gtk_notebook_get_n_pages(n: *mut GtkWidget) -> c_int;
    fn gtk_notebook_remove_page(n: *mut GtkWidget, i: c_int);
    fn gtk_notebook_set_tab_label_text(n: *mut GtkWidget, child: *mut GtkWidget, s: *const c_char);
    fn gtk_widget_show_all(w: *mut GtkWidget);
    fn gtk_widget_destroy(w: *mut GtkWidget);
    fn gtk_widget_grab_focus(w: *mut GtkWidget);
    fn gtk_widget_set_tooltip_text(w: *mut GtkWidget, s: *const c_char);
    fn gtk_css_provider_new() -> *mut c_void;
    fn gtk_css_provider_load_from_data(p: *mut c_void, data: *const c_char, len: isize, err: *mut *mut c_void) -> c_int;
    fn gtk_style_context_add_provider_for_screen(screen: *mut c_void, p: *mut c_void, prio: c_uint);
    fn gdk_screen_get_default() -> *mut c_void;
    fn g_signal_connect_data(inst: *mut c_void, sig: *const c_char, cb: GCallback, data: *mut c_void, destroy: *mut c_void, flags: c_int) -> c_ulong;
    fn g_timeout_add(ms: c_uint, cb: Option<unsafe extern "C" fn(*mut c_void) -> c_int>, data: *mut c_void) -> c_uint;
    fn g_object_set_data(o: *mut c_void, k: *const c_char, v: *mut c_void);
    fn g_object_get_data(o: *mut c_void, k: *const c_char) -> *mut c_void;

    fn webkit_web_view_new() -> *mut GtkWidget;
    fn webkit_web_view_new_with_context(ctx: *mut c_void) -> *mut GtkWidget;
    fn webkit_web_context_new_ephemeral() -> *mut c_void;
    fn webkit_web_context_get_default() -> *mut c_void;
    fn webkit_web_view_load_uri(v: *mut GtkWidget, uri: *const c_char);
    fn webkit_web_view_load_html(v: *mut GtkWidget, html: *const c_char, base: *const c_char);
    fn webkit_web_view_go_back(v: *mut GtkWidget);
    fn webkit_web_view_go_forward(v: *mut GtkWidget);
    fn webkit_web_view_reload(v: *mut GtkWidget);
    fn webkit_web_view_stop_loading(v: *mut GtkWidget);
    fn webkit_web_view_get_uri(v: *mut GtkWidget) -> *const c_char;
    fn webkit_web_view_get_title(v: *mut GtkWidget) -> *const c_char;
    fn webkit_web_view_set_zoom_level(v: *mut GtkWidget, z: f64);
    fn webkit_web_view_get_zoom_level(v: *mut GtkWidget) -> f64;
    fn webkit_web_view_set_is_muted(v: *mut GtkWidget, m: c_int);
    fn webkit_web_view_run_javascript(v: *mut GtkWidget, script: *const c_char, cancellable: *mut c_void, cb: *mut c_void, data: *mut c_void);
    fn webkit_download_set_destination(d: *mut c_void, uri: *const c_char);
}

fn cs(s: &str) -> CString { CString::new(s).unwrap_or_else(|_| CString::new("").unwrap()) }
unsafe fn connect(obj: *mut GtkWidget, sig: &str, cb: GCallback, data: *mut c_void) {
    g_signal_connect_data(obj, cs(sig).as_ptr(), cb, data, ptr::null_mut(), 0);
}
unsafe fn cstr(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
}

struct Tab { view: *mut GtkWidget, ember: bool, deadline: u64 }
struct App {
    window: *mut GtkWidget, notebook: *mut GtkWidget, entry: *mut GtkWidget,
    fire: *mut GtkWidget, tabs: Vec<Tab>, theme: usize,
}
impl App {
    unsafe fn current_view(&self) -> *mut GtkWidget {
        let i = gtk_notebook_get_current_page(self.notebook);
        if i < 0 { ptr::null_mut() } else { gtk_notebook_get_nth_page(self.notebook, i) }
    }
    unsafe fn sync_entry(&self) {
        let v = self.current_view();
        if !v.is_null() {
            let uri = cstr(webkit_web_view_get_uri(v));
            if uri.contains("madify.local") { gtk_entry_set_text(self.entry, cs("about:madify").as_ptr()); } else if !uri.is_empty() && uri != "about:blank" { gtk_entry_set_text(self.entry, cs(&uri).as_ptr()); }
        }
    }
}

const THEMES: &[(&str, &str, &str)] = &[
    ("Volcano", "#1a0f0a", "#ff6b35"), ("Midnight", "#0b1026", "#7aa2ff"),
    ("Forest", "#0d1f16", "#4ade80"), ("Ocean", "#06202b", "#22d3ee"),
    ("Rose", "#2b0f1c", "#fb7185"), ("Amber", "#241a05", "#fbbf24"),
    ("Violet", "#1c1033", "#a78bfa"), ("Mono", "#111111", "#e5e5e5"),
    ("Paper", "#f5efe4", "#b45309"), ("Mint", "#e6fff5", "#059669"),
    ("Sky", "#e8f4ff", "#0284c7"), ("Ember", "#200d05", "#f97316"),
];
unsafe fn apply_theme(app: &App) {
    let (name, bg, accent) = THEMES[app.theme % THEMES.len()];
    let dark = !matches!(name, "Paper" | "Mint" | "Sky");
    let fg = if dark { "#f5f5f5" } else { "#1a1a1a" };
    let css = format!(
        "window,box,notebook,headerbar{{background:{bg};color:{fg};}} \
         button{{background:alpha({accent},0.18);color:{fg};border:1px solid {accent};border-radius:8px;padding:4px 10px;}} \
         button:hover{{background:{accent};color:#111;}} \
         entry{{background:alpha({fg},0.08);color:{fg};border:1px solid {accent};border-radius:10px;padding:6px;}} \
         notebook tab{{background:alpha({accent},0.15);color:{fg};padding:4px 10px;}} \
         notebook tab:checked{{background:{accent};color:#111;}} label{{color:{fg};}}");
    let provider = gtk_css_provider_new();
    gtk_css_provider_load_from_data(provider, cs(&css).as_ptr(), -1, ptr::null_mut());
    gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), provider, 800);
    gtk_window_set_title(app.window, cs(&format!("Madify Linux — {}", name)).as_ptr());
}

fn homepage() -> String {
    r#"<!doctype html><html><head><meta charset="utf-8"><style>
    body{margin:0;font-family:sans-serif;background:linear-gradient(#1a0f2e,#3b1408 60%,#120806);color:#fff;text-align:center;min-height:100vh}
    h1{font-size:56px;margin:8vh 0 0}.sub{opacity:.85}
    .volcano{font-size:180px;line-height:1;filter:drop-shadow(0 0 var(--glow,20px) #ff6b35)}
    #mem{font-size:22px;color:#ffb38a} a{color:#ffd166;margin:0 10px;font-size:18px}
    </style></head><body>
    <h1>Madify</h1><p class="sub">Browser ringan Rust untuk Linux — apinya menyala sesuai memori.</p>
    <div class="volcano" id="v">🌋</div><p id="mem">Fire meter: …</p>
    <p><a href="https://duckduckgo.com">DuckDuckGo</a><a href="https://www.google.com">Google</a>
    <a href="https://www.youtube.com">YouTube</a><a href="https://github.com">GitHub</a></p>
    <p class="sub">Ctrl+T tab baru · Ctrl+Shift+T tab bara (privat, hangus 5 menit) · Ctrl+W tutup · Ctrl+L alamat</p>
    <script>function setMemory(mb){document.getElementById('mem').textContent='Fire meter: '+mb+' MB';
    document.getElementById('v').style.setProperty('--glow',Math.min(90,10+mb/8)+'px');}</script>
    </body></html>"#.to_string()
}

fn normalize(input: &str) -> String {
    let s = input.trim();
    if s.is_empty() { return "about:madify".into(); }
    if s.starts_with("http://") || s.starts_with("https://") || s.starts_with("about:") || s.starts_with("file://") {
        return s.into();
    }
    if !s.contains(' ') && s.contains('.') { return format!("https://{}", s); }
    format!("https://duckduckgo.com/?q={}", s.replace(' ', "+"))
}

unsafe fn new_tab(app: *mut App, uri: &str, ember: bool) {
    let a = &mut *app;
    let view = if ember {
        webkit_web_view_new_with_context(webkit_web_context_new_ephemeral())
    } else { webkit_web_view_new() };
    let label = if ember { "🔥 Bara" } else { "Tab baru" };
    let idx = gtk_notebook_append_page(a.notebook, view, gtk_label_new(cs(label).as_ptr()));
    let deadline = if ember { now_secs() + 300 } else { 0 };
    a.tabs.push(Tab { view, ember, deadline });
    g_signal_connect_data(view, cs("notify::title").as_ptr(), Some(std::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int, unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(on_title)), app as *mut c_void, ptr::null_mut(), 0);
    g_signal_connect_data(view, cs("notify::uri").as_ptr(), Some(std::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int, unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(on_uri)), app as *mut c_void, ptr::null_mut(), 0);
    gtk_widget_show_all(a.window);
    gtk_notebook_set_current_page(a.notebook, idx);
    if uri == "about:madify" {
        webkit_web_view_load_html(view, cs(&homepage()).as_ptr(), ptr::null());
        gtk_entry_set_text(a.entry, cs("about:madify").as_ptr());
    } else {
        webkit_web_view_load_uri(view, cs(&normalize(uri)).as_ptr());
    }
}
fn now_secs() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn rss_mb() -> u64 {
    std::fs::read_to_string("/proc/self/status").ok()
        .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).map(|l| l.to_string()))
        .and_then(|l| l.split_whitespace().nth(1).and_then(|n| n.parse::<u64>().ok()))
        .map(|kb| kb / 1024).unwrap_or(0)
}

unsafe extern "C" fn on_title(view: *mut c_void, _pspec: *mut c_void, app: *mut c_void) -> c_int {
    let a = &*(app as *mut App);
    let view = view as *mut GtkWidget;
    let mut title = cstr(webkit_web_view_get_title(view));
    if title.is_empty() { title = "Madify".into(); }
    if title.chars().count() > 28 { title = title.chars().take(28).collect::<String>() + "…"; }
    if let Some(t) = a.tabs.iter().find(|t| t.view == view) {
        if t.ember { title = format!("🔥 {}", title); }
    }
    gtk_notebook_set_tab_label_text(a.notebook, view, cs(&title).as_ptr());
    0
}
unsafe extern "C" fn on_uri(_v: *mut c_void, _pspec: *mut c_void, app: *mut c_void) -> c_int { (*(app as *mut App)).sync_entry(); 0 }
unsafe extern "C" fn on_switch(_n: *mut c_void, app: *mut c_void) -> c_int {
    // switch-page has extra args; entry syncs on next tick via timer too
    let a = &*(app as *mut App); a.sync_entry(); 0
}
unsafe extern "C" fn on_back(_b: *mut c_void, app: *mut c_void) -> c_int { let v = (*(app as *mut App)).current_view(); if !v.is_null() { webkit_web_view_go_back(v); } 0 }
unsafe extern "C" fn on_fwd(_b: *mut c_void, app: *mut c_void) -> c_int { let v = (*(app as *mut App)).current_view(); if !v.is_null() { webkit_web_view_go_forward(v); } 0 }
unsafe extern "C" fn on_reload(_b: *mut c_void, app: *mut c_void) -> c_int { let v = (*(app as *mut App)).current_view(); if !v.is_null() { webkit_web_view_reload(v); } 0 }
unsafe extern "C" fn on_home(_b: *mut c_void, app: *mut c_void) -> c_int {
    let a = &*(app as *mut App); let v = a.current_view();
    if !v.is_null() { webkit_web_view_load_html(v, cs(&homepage()).as_ptr(), ptr::null()); gtk_entry_set_text(a.entry, cs("about:madify").as_ptr()); }
    0
}
unsafe extern "C" fn on_new(_b: *mut c_void, app: *mut c_void) -> c_int { new_tab(app as *mut App, "about:madify", false); 0 }
unsafe extern "C" fn on_ember(_b: *mut c_void, app: *mut c_void) -> c_int { new_tab(app as *mut App, "https://duckduckgo.com", true); 0 }
unsafe extern "C" fn on_close(_b: *mut c_void, app: *mut c_void) -> c_int {
    let a = &mut *(app as *mut App);
    let i = gtk_notebook_get_current_page(a.notebook);
    if i >= 0 {
        let v = gtk_notebook_get_nth_page(a.notebook, i);
        a.tabs.retain(|t| t.view != v);
        gtk_notebook_remove_page(a.notebook, i);
    }
    if gtk_notebook_get_n_pages(a.notebook) == 0 { new_tab(app as *mut App, "about:madify", false); }
    0
}
unsafe extern "C" fn on_sleep(_b: *mut c_void, app: *mut c_void) -> c_int {
    let a = &*(app as *mut App); let cur = a.current_view();
    for t in &a.tabs { if t.view != cur { webkit_web_view_stop_loading(t.view); webkit_web_view_set_is_muted(t.view, 1); } }
    0
}
unsafe extern "C" fn on_theme(_b: *mut c_void, app: *mut c_void) -> c_int {
    let a = &mut *(app as *mut App); a.theme = (a.theme + 1) % THEMES.len(); apply_theme(a); 0
}
unsafe extern "C" fn on_zoom_in(_b: *mut c_void, app: *mut c_void) -> c_int { let v = (*(app as *mut App)).current_view(); if !v.is_null() { webkit_web_view_set_zoom_level(v, webkit_web_view_get_zoom_level(v) + 0.1); } 0 }
unsafe extern "C" fn on_zoom_out(_b: *mut c_void, app: *mut c_void) -> c_int { let v = (*(app as *mut App)).current_view(); if !v.is_null() { webkit_web_view_set_zoom_level(v, (webkit_web_view_get_zoom_level(v) - 0.1).max(0.3)); } 0 }
unsafe extern "C" fn on_go(_e: *mut c_void, app: *mut c_void) -> c_int {
    let a = &*(app as *mut App);
    let text = cstr(gtk_entry_get_text(a.entry));
    let v = a.current_view();
    if !v.is_null() {
        if text.trim() == "about:madify" { on_home(ptr::null_mut(), app); }
        else { webkit_web_view_load_uri(v, cs(&normalize(&text)).as_ptr()); }
        gtk_widget_grab_focus(v);
    }
    0
}
unsafe extern "C" fn on_destroy(_w: *mut c_void, _d: *mut c_void) -> c_int { gtk_main_quit(); 0 }

#[repr(C)]
struct GdkEventKey {
    _type: c_int, _window: *mut c_void, _send: i8, _time: u32,
    state: c_uint, keyval: c_uint, _len: c_int, _string: *mut c_char,
    _hw: u16, _group: u8, _is_mod: c_uint,
}
unsafe extern "C" fn on_key(_w: *mut c_void, app: *mut c_void) -> c_int {
    // event pointer arrives as second arg in real signal; handled via on_key2 below
    let _ = app; 0
}
// GTK key-press-event: (widget, event, user_data) — use 3-arg callback
unsafe extern "C" fn on_key2(_w: *mut c_void, event: *mut c_void, app: *mut c_void) -> c_int {
    let ev = &*(event as *const GdkEventKey);
    let ctrl = ev.state & 4 != 0; let shift = ev.state & 1 != 0;
    let a = &*(app as *mut App);
    match (ctrl, shift, ev.keyval) {
        (true, false, 0x74) => { new_tab(app as *mut App, "about:madify", false); 1 }        // Ctrl+T
        (true, true, 0x54) => { new_tab(app as *mut App, "https://duckduckgo.com", true); 1 } // Ctrl+Shift+T
        (true, _, 0x77) => { on_close(ptr::null_mut(), app); 1 }                               // Ctrl+W
        (true, _, 0x6c) => { gtk_widget_grab_focus(a.entry); 1 }                               // Ctrl+L
        (true, _, 0x72) => { on_reload(ptr::null_mut(), app); 1 }                              // Ctrl+R
        _ => 0,
    }
}

unsafe extern "C" fn on_download_started(_ctx: *mut c_void, download: *mut c_void, _d: *mut c_void) -> c_int {
    g_signal_connect_data(download, cs("decide-destination").as_ptr(),
        Some(std::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_char, *mut c_void) -> c_int, unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(on_decide_dest)),
        ptr::null_mut(), ptr::null_mut(), 0);
    0
}
unsafe extern "C" fn on_decide_dest(download: *mut c_void, suggested: *mut c_char, _d: *mut c_void) -> c_int {
    let name = cstr(suggested);
    let name = if name.is_empty() { "download".to_string() } else { name };
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let dir = format!("{}/Downloads", home);
    let _ = std::fs::create_dir_all(&dir);
    let uri = format!("file://{}/{}", dir, name.replace(' ', "%20"));
    webkit_download_set_destination(download, cs(&uri).as_ptr());
    1
}

unsafe extern "C" fn tick(app: *mut c_void) -> c_int {
    let a = &mut *(app as *mut App);
    let mb = rss_mb();
    gtk_label_set_text(a.fire, cs(&format!("🔥 {} MB", mb)).as_ptr());
    let v = a.current_view();
    if !v.is_null() {
        let uri = cstr(webkit_web_view_get_uri(v));
        if uri.is_empty() || uri.contains("madify") || uri == "about:blank" {
            webkit_web_view_run_javascript(v, cs(&format!("setMemory({})", mb)).as_ptr(), ptr::null_mut(), ptr::null_mut(), ptr::null_mut());
        }
    }
    // Ember tabs burn out
    let now = now_secs();
    let expired: Vec<*mut GtkWidget> = a.tabs.iter().filter(|t| t.ember && t.deadline > 0 && now >= t.deadline).map(|t| t.view).collect();
    for view in expired {
        for i in 0..gtk_notebook_get_n_pages(a.notebook) {
            if gtk_notebook_get_nth_page(a.notebook, i) == view { gtk_notebook_remove_page(a.notebook, i); break; }
        }
        a.tabs.retain(|t| t.view != view);
    }
    if gtk_notebook_get_n_pages(a.notebook) == 0 { new_tab(app as *mut App, "about:madify", false); }
    1 // continue
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--version" || a == "-V") { println!("madify-linux 0.1.0"); return; }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("Madify Linux — browser ringan Rust + WebKitGTK\nPakai: madify [URL]\nCtrl+T tab · Ctrl+Shift+T tab bara privat · Ctrl+W tutup · Ctrl+L alamat");
        return;
    }
    unsafe {
        gtk_init(ptr::null_mut(), ptr::null_mut());
        let window = gtk_window_new(0);
        gtk_window_set_title(window, cs("Madify Linux").as_ptr());
        gtk_window_set_default_size(window, 1200, 800);
        let vbox = gtk_box_new(1, 4);
        gtk_container_add(window, vbox);
        let bar = gtk_box_new(0, 4);
        gtk_box_pack_start(vbox, bar, 0, 0, 4);

        let app = Box::into_raw(Box::new(App {
            window, notebook: gtk_notebook_new(), entry: gtk_entry_new(),
            fire: gtk_label_new(cs("🔥 … MB").as_ptr()), tabs: Vec::new(), theme: 0,
        }));
        let a = &*app;
        let mk = |label: &str, tip: &str, cb: GCallback| -> *mut GtkWidget {
            let b = gtk_button_new_with_label(cs(label).as_ptr());
            gtk_widget_set_tooltip_text(b, cs(tip).as_ptr());
            connect(b, "clicked", cb, app as *mut c_void);
            gtk_box_pack_start(bar, b, 0, 0, 2);
            b
        };
        mk("←", "Kembali", Some(on_back));
        mk("→", "Maju", Some(on_fwd));
        mk("↻", "Muat ulang (Ctrl+R)", Some(on_reload));
        mk("🌋", "Beranda Madify", Some(on_home));
        gtk_entry_set_placeholder_text(a.entry, cs("Alamat atau pencarian…").as_ptr());
        connect(a.entry, "activate", Some(on_go), app as *mut c_void);
        gtk_box_pack_start(bar, a.entry, 1, 1, 2);
        mk("+", "Tab baru (Ctrl+T)", Some(on_new));
        mk("🔥", "Tab bara privat — hangus 5 menit (Ctrl+Shift+T)", Some(on_ember));
        mk("✕", "Tutup tab (Ctrl+W)", Some(on_close));
        mk("💤", "Tidurkan tab lain", Some(on_sleep));
        mk("🎨", "Ganti tema (12 tema)", Some(on_theme));
        mk("−", "Zoom out", Some(on_zoom_out));
        mk("+🔍", "Zoom in", Some(on_zoom_in));
        gtk_box_pack_start(bar, a.fire, 0, 0, 6);
        gtk_box_pack_start(vbox, a.notebook, 1, 1, 0);

        connect(window, "destroy", Some(on_destroy), ptr::null_mut());
        g_signal_connect_data(window, cs("key-press-event").as_ptr(),
            Some(std::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int, unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(on_key2)),
            app as *mut c_void, ptr::null_mut(), 0);
        // Downloads -> ~/Downloads
        let ctx = webkit_web_context_get_default();
        g_signal_connect_data(ctx, cs("download-started").as_ptr(),
            Some(std::mem::transmute::<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> c_int, unsafe extern "C" fn(*mut c_void, *mut c_void) -> c_int>(on_download_started)),
            ptr::null_mut(), ptr::null_mut(), 0);

        apply_theme(a);
        let start = args.get(1).cloned().unwrap_or_else(|| "about:madify".into());
        new_tab(app, &start, false);
        gtk_widget_show_all(window);
        g_timeout_add(2000, Some(tick), app as *mut c_void);
        gtk_main();
    }
}
