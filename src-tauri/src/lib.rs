pub mod modules;

use modules::{agent, fs, fs_backend, git, history, ipc, lsp, net, param_complete, pty, secrets, shell, shell_history, sidecar, ssh, workspace};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
#[cfg(debug_assertions)]
use std::net::TcpStream;
#[cfg(debug_assertions)]
use tauri_plugin_dialog::DialogExt;
use tauri::{Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
#[cfg(target_os = "macos")]
use tauri::{PhysicalPosition, WindowEvent};
use tauri_plugin_window_state::StateFlags;

/// Launch target per window label. Drained on first read so HMR / re-mounts
/// can't replay the launch dir or files.
///
/// Keyed by label since #64: one process now owns several main windows — the
/// second exe launch hands its argv to the running process instead of starting
/// a competing process (which was overwriting `tdsf-spaces.json`), and each
/// window must receive its own "Open With" target.
#[derive(Default)]
struct LaunchTargets(Mutex<HashMap<String, LaunchTarget>>);

impl LaunchTargets {
    fn seed(&self, label: &str, target: LaunchTarget) {
        self.0
            .lock()
            .expect("LaunchTargets mutex poisoned")
            .insert(label.to_string(), target);
    }

    fn take_dir(&self, label: &str) -> Option<String> {
        self.0
            .lock()
            .expect("LaunchTargets mutex poisoned")
            .get_mut(label)
            .and_then(|target| target.dir.take())
    }

    fn take_files(&self, label: &str) -> Vec<String> {
        self.0
            .lock()
            .expect("LaunchTargets mutex poisoned")
            .get_mut(label)
            .map(|target| std::mem::take(&mut target.files))
            .unwrap_or_default()
    }

    fn discard(&self, label: &str) {
        self.0
            .lock()
            .expect("LaunchTargets mutex poisoned")
            .remove(label);
    }
}

#[tauri::command]
fn get_launch_dir(label: String, state: State<'_, LaunchTargets>) -> Option<String> {
    state.take_dir(&label)
}

#[tauri::command]
fn get_launch_files(label: String, state: State<'_, LaunchTargets>) -> Vec<String> {
    state.take_files(&label)
}

enum LaunchEntry {
    Dir(PathBuf),
    File(PathBuf),
}

#[derive(Default, Debug, Clone, PartialEq)]
struct LaunchTarget {
    dir: Option<String>,
    files: Vec<String>,
}

/// First dir arg (else the first file's parent) becomes the workspace; every
/// file arg is opened. Kept free of fs/env access so it stays unit-testable.
fn resolve_launch_target(entries: Vec<LaunchEntry>) -> LaunchTarget {
    let mut dir = None;
    let mut files = Vec::new();
    for entry in entries {
        match entry {
            LaunchEntry::Dir(path) => {
                if dir.is_none() {
                    dir = Some(fs::to_canon(&path));
                }
            }
            LaunchEntry::File(path) => {
                if dir.is_none() {
                    dir = path.parent().map(fs::to_canon);
                }
                files.push(fs::to_canon(&path));
            }
        }
    }
    LaunchTarget { dir, files }
}

/// Same argv semantics for a handoff from a rejected second instance (#64):
/// args[0] is that process's own exe path, so skip it here just like `skip(1)`
/// does on a cold start.
fn launch_target_from_args<I, S>(args: I) -> LaunchTarget
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let entries = args
        .into_iter()
        .skip(1)
        .filter(|arg| !arg.as_ref().starts_with('-'))
        .filter_map(|arg| std::fs::canonicalize(arg.as_ref()).ok())
        .filter_map(|path| {
            let meta = std::fs::metadata(&path).ok()?;
            Some(if meta.is_dir() {
                LaunchEntry::Dir(path)
            } else {
                LaunchEntry::File(path)
            })
        })
        .collect();
    resolve_launch_target(entries)
}

fn parse_launch_target() -> LaunchTarget {
    launch_target_from_args(std::env::args())
}

/// True for the main window family: "main", "main-2", "main-3", …
/// Any `main-<digits>` counts, so a label produced elsewhere can never be
/// mistaken for a free slot by `next_main_label`.
fn is_main_label(label: &str) -> bool {
    label == "main"
        || label
            .strip_prefix("main-")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Pick the next free main label. "main" stays label #1 so every existing
/// `get_webview_window("main")` caller (settings parent, macOS lifecycle, the
/// capability lists) keeps working; extra windows start at main-2.
fn next_main_label(existing: &[String]) -> String {
    if !existing.iter().any(|l| is_main_label(l)) {
        return "main".to_string();
    }
    let mut n: u32 = 2;
    loop {
        let candidate = format!("main-{n}");
        if !existing.iter().any(|l| l == &candidate) {
            return candidate;
        }
        n += 1;
    }
}

/// 让操作系统裁窗口圆角（Windows 11 的 DWM）。
///
/// 2026-09-25 口径（用户实测后拍板「让系统裁圆角」）：上一版是「窗口真透明 + CSS 自绘
/// 16px 弧」，代价是**弧外那一块必然透出后面的东西** —— 他桌面上开着白色资源管理器，
/// 圆角看着就是"多了一块白"（真机读数：页面在弧外 alpha=0，那块的颜色 == 窗口外紧邻像素）。
/// 现在窗口不透明、底色取深灰，圆角整个交给 DWM（微信/VS Code 同一做法），
/// CSS 侧 `--window-radius` 归零：两套半径叠在一起还会多出一道月牙。
///
/// 失败只记日志：Win10 上没有这个属性 ⇒ 退化成方角，比弹窗报错合适。
#[cfg(target_os = "windows")]
fn apply_dwm_rounded_corners(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
    };
    // tauri 的 hwnd() 返回 `windows` crate 的 HWND（元组结构体），而 windows-sys 那侧
    // 是同布局的裸指针别名 —— 取 .0 换过去，两个 crate 不必对齐版本。
    let Ok(hwnd) = window.hwnd() else {
        log::warn!("[chrome] 取不到 hwnd，圆角交给系统默认");
        return;
    };
    let preference: i32 = DWMWCP_ROUND;
    // windows-sys 0.61 里 DWMWA_* 是 i32，而该 API 的形参声明成 u32；载荷是 4 字节 i32。
    let hr = unsafe {
        DwmSetWindowAttribute(
            hwnd.0,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &preference as *const i32 as *const core::ffi::c_void,
            core::mem::size_of::<i32>() as u32,
        )
    };
    if hr < 0 {
        log::warn!("[chrome] DwmSetWindowAttribute(裁圆角) 失败 hr=0x{hr:08X}");
    }
}

/// Open another main window in this process. #64: called for the "Open With"
/// handoff from a rejected second instance (and, since #166 ②, only for that —
/// a plain re-launch surfaces the window that is already open). The exe is
/// still the entry point for "new window", it just no longer starts a second
/// config-writing process. (An in-app menu entry would need a command wrapper;
/// deliberately not added, see ROADMAP #85.)
fn open_main_window(
    app: &tauri::AppHandle,
    state: &LaunchTargets,
    target: LaunchTarget,
) -> Result<String, String> {
    let base = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .cloned()
        .ok_or("app.windows[main] is not configured")?;
    let existing: Vec<String> = app.webview_windows().keys().cloned().collect();
    let label = next_main_label(&existing);

    if let Some(dir) = &target.dir {
        if let Some(registry) = app.try_state::<workspace::WorkspaceRegistry>() {
            let _ = registry.authorize(dir);
        }
    }
    let opened_dir = target.dir.clone().unwrap_or_else(|| "-".into());
    // Seed before build(): the new webview can invoke get_launch_dir as soon
    // as its page starts, and must not see another window's target.
    state.seed(&label, target);

    // Copy the configured main window instead of re-listing options:
    // additionalBrowserArgs has to be byte-identical across webviews that share
    // one WebView2 user-data folder, and the borderless/background-color titlebar
    // flags are the same story.
    let mut conf = base;
    conf.label = label.clone();
    conf.center = true;
    let window = match WebviewWindowBuilder::from_config(app, &conf).and_then(|b| b.build()) {
        Ok(window) => window,
        Err(e) => {
            state.discard(&label);
            return Err(format!("open_main_window({label}) failed: {e}"));
        }
    };
    // #64 的连带缺陷（2026-09-24 真机实测）：`WebviewWindowBuilder::from_config` 不搬 url
    // —— tauri 2.11.5 的 `WebviewBuilder::from_config` 只搬属性，所以复制出来的第二扇窗
    // 停在 `about:blank`（日志实测：建好之后 `window.url()` == "about:blank"）。
    // 入口地址从**已经加载好的主窗**取：dev 拿到 devUrl、发布拿到内嵌 dist，
    // 两边都不用写死常量，也不会让新窗和主窗不是同一个 origin。
    match app
        .get_webview_window("main")
        .and_then(|first| first.url().ok())
    {
        Some(entry) => {
            if let Err(e) = window.navigate(entry) {
                log::warn!("[main-window] '{label}' 导航到入口地址失败: {e}");
            }
        }
        None => log::warn!("[main-window] 取不到主窗入口地址，'{label}' 可能停在空白页"),
    }
    let _ = window.show();
    let _ = window.set_focus();
    // 复制出来的窗口也要自己请求一次裁角：DWM 的属性是按 hwnd 记的，不继承。
    #[cfg(target_os = "windows")]
    apply_dwm_rounded_corners(&window);
    log::info!("[main-window] opened '{label}' dir={opened_dir}");
    Ok(label)
}

/// Ordering key for the main window family: "main" is #1, "main-N" is N.
/// `None` for anything that isn't a main window. An absurd digit width (u32
/// overflow) still counts as a main window — `is_main_label` is the authority —
/// it just sorts last.
fn main_label_order(label: &str) -> Option<u32> {
    if !is_main_label(label) {
        return None;
    }
    if label == "main" {
        return Some(1);
    }
    Some(label["main-".len()..].parse::<u32>().unwrap_or(u32::MAX))
}

/// The main window a plain re-launch should surface: the base label when it is
/// still open, else the lowest-numbered extra window, else `None`.
fn first_main_label(existing: &[String]) -> Option<String> {
    existing
        .iter()
        .filter_map(|label| main_label_order(label).map(|order| (order, label.clone())))
        .min_by_key(|(order, label)| (*order, label.clone()))
        .map(|(_, label)| label)
}

/// What a rejected second launch should do with the argv it handed over.
///
/// #166 ② (2026-09-28): double-clicking the shortcut again must not open another
/// window. Each main window owns its own SSH connections (#89/#117), so extra
/// windows meant extra live shells the user never asked for. A plain launch —
/// no "Open With" target in argv — therefore surfaces the window already open.
/// A launch that *does* carry a target stays on #64's path, because "打开方式"
/// is a deliberate "open this somewhere" act. Nothing to surface (no main
/// window open) falls back to building one.
#[derive(Debug, PartialEq)]
enum SecondLaunch {
    Surface(String),
    Open(LaunchTarget),
}

fn plan_second_launch(target: LaunchTarget, existing: &[String]) -> SecondLaunch {
    if target.dir.is_none() && target.files.is_empty() {
        if let Some(label) = first_main_label(existing) {
            return SecondLaunch::Surface(label);
        }
    }
    SecondLaunch::Open(target)
}

/// True for the settings window family: "settings", "settings-1", "settings-2", …
fn is_settings_label(label: &str) -> bool {
    label == "settings"
        || label
            .strip_prefix("settings-")
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
}

/// Pick the first free settings label. A dead settings window keeps its label
/// registered forever (tauri only frees a label on the `Destroyed` event, which
/// a zombie already missed), so recovery must rebuild under a fresh label.
fn next_settings_label(existing: &[String]) -> String {
    if !existing.iter().any(|l| l == "settings") {
        return "settings".to_string();
    }
    let mut n: u32 = 1;
    loop {
        let candidate = format!("settings-{n}");
        if !existing.iter().any(|l| l == &candidate) {
            return candidate;
        }
        n += 1;
    }
}

#[tauri::command]
async fn open_settings_window(app: tauri::AppHandle, tab: Option<String>) -> Result<(), String> {
    let url_path = match tab.as_deref() {
        Some(t) if !t.is_empty() => format!("settings.html?tab={}", t),
        _ => "settings.html".to_string(),
    };

    // TDSF fix (2026-07-30): a settings window whose native window/webview died
    // (e.g. failed WebView2 creation) stays registered as a zombie label — every
    // dispatcher call fails with FailedToReceiveMessage and the old code
    // swallowed those errors, so the button silently did nothing forever.
    // Probe liveness first; only reuse a window that still answers.
    let mut dead_labels: Vec<String> = Vec::new();
    for (label, window) in app.webview_windows() {
        if !is_settings_label(&label) {
            continue;
        }
        if window.is_visible().is_err() {
            dead_labels.push(label);
            continue;
        }
        if let Err(e) = window.set_always_on_top(true) {
            log::warn!("settings window '{label}': set_always_on_top failed: {e}");
        }
        if let Err(e) = window.show() {
            log::warn!("settings window '{label}': show failed: {e}");
        }
        if let Err(e) = window.set_focus() {
            log::warn!("settings window '{label}': set_focus failed: {e}");
        }
        if let Some(t) = tab.as_deref().filter(|s| !s.is_empty()) {
            // emit() serializes via JSON — no string-escape footgun, unlike
            // eval() with format!(). Frontend listens via Tauri event API.
            let _ = window.emit("tdsf:settings-tab", t);
        }
        return Ok(());
    }
    if !dead_labels.is_empty() {
        log::warn!(
            "open_settings_window: dead settings window(s) {dead_labels:?} still registered; building a replacement"
        );
    }

    let existing: Vec<String> = app.webview_windows().keys().cloned().collect();
    let label = next_settings_label(&existing);
    let builder = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(url_path.into()))
        // 与 settings.html 的 <title> 必须一字不差（页面加载后 document.title 会盖掉这里，
        // 两处不一致就是"同一个可见事实两个主人"）。漂移闸：
        // src/modules/settings/settingsWindowTitle.test.ts
        .title("TDSF 设置")
        .inner_size(900.0, 700.0)
        .min_inner_size(820.0, 620.0)
        .resizable(true)
        .visible(false)
        // Keep settings above the main app window so it doesn't get hidden
        // when the user clicks back into the editor or terminal (#33).
        .always_on_top(true);

    // WebView2 只允许同一 user-data folder 上所有 webview 用**完全相同**的启动
    // 参数，否则第二个 webview 直接 0x8007139F ERROR_INVALID_STATE。参数现在写在
    // 配置的 app.windows[label=main].additionalBrowserArgs 里（发布版只有
    // --disable-gpu；dev 由 tauri.dev.conf.json 追加 CDP 端口），settings 窗必须
    // 原样继承，否则一打开设置窗口就崩。
    let main_browser_args = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == "main")
        .and_then(|w| w.additional_browser_args.clone());
    let builder = match &main_browser_args {
        Some(args) => builder.additional_browser_args(args),
        None => builder,
    };

    // Tie lifecycle to the main window so settings minimizes/closes with it.
    // macOS: skip parent() — child + always_on_top leaves the settings webview
    // behind the main window except while the parent is being dragged (#33).
    #[cfg(not(target_os = "macos"))]
    let builder = if let Some(main) = app.get_webview_window("main") {
        builder.parent(&main).map_err(|e| e.to_string())?
    } else {
        builder
    };

    #[cfg(target_os = "macos")]
    let builder = builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true);

    // On Linux/Windows we render our own titlebar, so drop native chrome.
    // 2026-09-25：这里以前还写 `.transparent(true)` —— 那是"CSS 自绘圆角"的一半，
    // 结果是弧外透出桌面（用户报"圆角多了一块白"）。现在与主窗同一口径：
    // 不透明 + 深色底，圆角交给系统（见 apply_dwm_rounded_corners）。
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let builder = builder
        .decorations(false)
        .transparent(false)
        .background_color(tauri::window::Color(0x1a, 0x1a, 0x1a, 0xff));

    // macOS 分支后面还要用 window 定位；Linux/Windows 只在这里建一次
    let _window = builder.build().map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    apply_dwm_rounded_corners(&_window);

    // Some Linux compositors (GNOME/Mutter with CSD-by-default) ignore the
    // builder-time decorations flag — re-assert it after realize.
    #[cfg(target_os = "linux")]
    {
        let _ = _window.set_decorations(false);
    }

    #[cfg(target_os = "macos")]
    if let Some(main) = app.get_webview_window("main") {
        if let (Ok(main_pos), Ok(main_size), Ok(settings_size)) = (
            main.outer_position(),
            main.outer_size(),
            _window.outer_size(),
        ) {
            let x = main_pos.x
                + ((main_size.width as i32).saturating_sub(settings_size.width as i32)) / 2;
            let y = main_pos.y
                + ((main_size.height as i32).saturating_sub(settings_size.height as i32)) / 2;
            let _ = _window.set_position(PhysicalPosition::new(x, y));
        } else {
            let _ = _window.center();
        }
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(windows)]
    {
        let args: Vec<String> = std::env::args().collect();
        if args.get(1).map(String::as_str) == Some("__tdsf_notify") {
            if let (Some(agent), Some(event)) = (args.get(2), args.get(3)) {
                agent::emit_conout_marker(agent, event);
            }
            use std::io::Write;
            let mut out = std::io::stdout();
            let _ = out.write_all(b"{}");
            let _ = out.flush();
            std::process::exit(0);
        }
    }

    let launch = parse_launch_target();
    let cli_dir = launch.dir.clone();
    workspace::init_launch_cwd(cli_dir.as_deref());

    // WebView2 启动参数（--disable-gpu 挡远程桌面/旧显卡的间歇性黑屏；dev 再开
    // CDP 探针口）只能来自配置：app.windows[label=main].additionalBrowserArgs。
    //
    // 2026-09-18 的 R1 修复曾把参数改成走进程级环境变量
    // WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS，起因是调试端口写在平台配置文件里、
    // 被一起合进了发布版安装包（同机任意进程都能连进主窗执行任意 JS）。
    // **2026-09-19 真机取证：这条环境变量路线完全不生效** —— dev 实例起来后
    // msedgewebview2.exe 的命令行里既没有 --disable-gpu 也没有调试端口，9222
    // 也没人监听。也就是说 R1 之后连"黑屏缓解"那道措施都是空的。
    // 现在回到配置驱动：发布版只带 --disable-gpu，调试端口只写在
    // tauri.dev.conf.json（仅 pnpm tauri:dev 加载）。
    // src/app/tauri-dev-isolation.test.ts 钉住"发布路径不得出现调试端口"。

    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default();
    // 注：必须用「赋值语句块」而非 `let builder = ...` 重新绑定——
    // 后者会遮蔽上面的 mut 绑定，导致紧随其后的 debug 分支赋值报 E0384
    // （该路径仅在 Linux 下编译，Windows 本地与 Windows CI 都走不到）。
    #[cfg(target_os = "linux")]
    {
        builder = builder.plugin(tauri_plugin_clipboard_manager::init());
    }
    // SHOULD-FIX-2 (2026-09-04): dialog 插件仅在 debug 构建加载
    // （功能仅用于 dev 预检弹窗，release 构建无需加载）
    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(tauri_plugin_dialog::init());
    }
    // #64 (2026-09-20): 写配置文件的进程只允许有一个。再启动一次 exe（双击图标、
    // 资源管理器"打开方式"、命令行带路径）不再另起一个进程 —— argv 交给已经在跑
    // 的那个进程，由它开一扇新的主窗。之前 14 个 tdsf-terminal-agent.exe 并存，
    // 每个进程各把内存里整个 spaces 数组覆写回 tdsf-spaces.json，后写者赢，
    // 用户看到的是"工作区自己消失了"。
    // #166 ② (2026-09-28): 上面那句"由它开一扇新的主窗"只对**带了打开目标**的启动
    // 成立。纯点快捷方式不再开新窗，改为把已经开着的那扇叫到前台 —— 每扇主窗各自
    // 持有自己的 SSH 连接（#89/#117），多开等于凭空多出一串没人要的 shell。
    // 放在插件链最前是官方建议的写法：单实例判定要早于其它插件初始化。
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let target = launch_target_from_args(&argv);
            let labels: Vec<String> = app.webview_windows().keys().cloned().collect();
            match plan_second_launch(target, &labels) {
                SecondLaunch::Surface(label) => match app.get_webview_window(&label) {
                    Some(window) => {
                        // 最小化时 set_focus 不会把它拉回前台；隐藏时（dev 里
                        // WebView2 建失败过）要先 show。判据按当前状态走，不无条件 show，
                        // 免得把用户故意摆在后面的窗口抢到他脸前。
                        if window.is_minimized().unwrap_or(false) {
                            let _ = window.unminimize();
                        }
                        if !window.is_visible().unwrap_or(true) {
                            let _ = window.show();
                        }
                        let _ = window.set_focus();
                        log::info!("[single-instance] surface existing window '{label}'")
                    }
                    None => log::error!(
                        "[single-instance] '{label}' 还在窗口表里但取不到句柄，忽略这次启动"
                    ),
                },
                SecondLaunch::Open(target) => {
                    let app = app.clone();
                    let open = move || {
                        // Windows sends the second launch via synchronous WM_COPYDATA.
                        // Never wait on WebView2 in that callback. Serialize label
                        // allocation through build, without locking the launch data.
                        #[cfg(target_os = "windows")]
                        static OPEN: Mutex<()> = Mutex::new(());
                        #[cfg(target_os = "windows")]
                        let Ok(_guard) = OPEN.lock() else {
                            log::error!("[single-instance] window creation lock poisoned");
                            return;
                        };
                        let Some(state) = app.try_state::<LaunchTargets>() else {
                            log::error!("[single-instance] LaunchTargets 未就绪");
                            return;
                        };
                        if let Err(e) = open_main_window(&app, state.inner(), target) {
                            log::error!("[single-instance] {e}");
                        }
                    };
                    #[cfg(target_os = "windows")]
                    tauri::async_runtime::spawn_blocking(open);
                    #[cfg(not(target_os = "windows"))]
                    open();
                }
            }
        }));
    }
    builder
        .plugin(tauri_plugin_shell::init())
        // TDSF 永久修复 (2026-08-09): 恢复 VISIBLE 状态保存。
        // 上游用 visible:false + 前端 JS show() 来避免 borderless 透明窗口闪烁。
        // 我们已将 tauri.conf.json 改为 visible:true（窗口启动即可见），
        // 所以不再需要跳过 VISIBLE 恢复。window_state 插件会记住用户上次
        // 的窗口位置和大小，同时正确恢复可见性。
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::all())
                .build(),
        )
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_notification::init())
        // #160 (2026-09-27): 自动更新。端点与验签公钥来自 tauri.conf.json 的
        // plugins.updater；更新产物的签名只在 CI 里做（base 配置的
        // createUpdaterArtifacts 保持 false，见 tauri.release.conf.json），
        // 所以本地 pnpm build:win 没有私钥也照样能出包。
        // Windows 上 install() 会直接 std::process::exit(0) 拉起安装器 ——
        // React 清理函数与 Rust 析构都不会跑，所以前端必须先完成关停序列
        // （结审批 / 断 SSH / 关 PTY / 停 sidecar）再调它，判据见
        // src/modules/update/installUpdate.test.ts。
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Info)
                // TDSF (#20): SSH 终端深度集成已实测通过 (CDP 验证 rendererPool 复用
                // JetBrainsMono 等宽字体 + 暗模式 token 正确), 诊断期结束, 还原 russh 为 Info.
                // 排查 SSH 问题临时开 Debug: 把下行注释解除即可, 不需改 RUST_LOG (无效).
                // .level_for("russh", tauri_plugin_log::log::LevelFilter::Debug)
                // TDSF 2026-08-01: Rust 日志落盘 <项目根>/src-tauri/.tdsf-data/rust.log
                // （dev 模式 current_dir 即 src-tauri；打包后为 exe 所在目录）。
                // 注意：Python 侧 sidecar.log 落在**项目根**的 .tdsf-data/，不是同一目录，
                // 两侧对账时别只盯一个文件夹。
                //
                // TDSF (#71, 2026-09-23): 下面三行都是**偏离库默认值**的必需配置，
                // 由 rust_log_rotation_tests 钉住，删回默认会让排障无从下手：
                // 1) 默认 max_file_size=40_000 + KeepOne 会在切分时 fs::remove_file
                //    直接删掉旧日志。SSH 每次 exec 打 4~6 条 INFO，40KB 只够两三分钟，
                //    rust.log 于是变成一块不断被抹掉的短时内存（#113① 对不上账的根因）。
                // 2) 默认时区 UTC，而 [python] 行的正文由 Python 打成的是本地时间，
                //    同一瞬间外内两层差 8 小时，肉眼对账必然算错。
                .max_file_size(4 * 1024 * 1024)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(3))
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .targets([
                    tauri_plugin_log::Target::new(
                        tauri_plugin_log::TargetKind::Stdout,
                    ),
                    tauri_plugin_log::Target::new(
                        tauri_plugin_log::TargetKind::Folder {
                            path: std::env::current_dir()
                                .unwrap_or_default()
                                .join(".tdsf-data"),
                            file_name: Some("rust.log".into()),
                        },
                    ),
                ])
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .setup(|_app| {
            // ================================================================
            // B1 (M0-2): dev 启动预检 — 探测 Vite dev server (端口 9300)
            // ================================================================
            // debug 构建内嵌 devUrl 指向 127.0.0.1:9300，Vite 未启动则 WebView
            // 加载失败 → 黑屏无提示。此处提前探测端口，失败时弹窗告知后退出。
            // release 构建跳过此检查（内嵌 dist 产物，不依赖 Vite）。
            #[cfg(debug_assertions)]
            {
                use tauri_plugin_dialog::MessageDialogKind;
                if TcpStream::connect("127.0.0.1:9300").is_err() {
                    // SHOULD-FIX-3 (2026-09-04): 直接在 setup 主线程阻塞调用 dialog，
                    // 不在后台线程调用 blocking_show()（macOS 上可能死锁）
                    let _ = _app.handle().dialog()
                        .message("Vite dev server 未启动 (端口 9300 无响应)\n\n请先运行 pnpm dev 或 启动-日志版.bat，再启动本程序。")
                        .title("TDSF Terminal Agent — Dev Server 未就绪")
                        .kind(MessageDialogKind::Error)
                        .blocking_show();
                    std::process::exit(1);
                }
            }

            // TDSF 永久修复 (2026-08-09): 后端兜底确保窗口可见。
            // 即使前端 JS 崩溃/HMR 重载导致 setFocus 失败，窗口也一定显示。
            if let Some(main) = _app.get_webview_window("main") {
                let _ = main.show();
                let _ = main.set_focus();
                // 他报的"圆角多了一块白"就是这扇窗的角 —— 主窗必须自己请求一次裁角。
                #[cfg(target_os = "windows")]
                apply_dwm_rounded_corners(&main);
            }

            // macOS skips parent() for the settings window, so tie its lifecycle
            // to the main window here instead. Other platforms keep parent().
            #[cfg(target_os = "macos")]
            if let Some(main) = _app.get_webview_window("main") {
                let handle = _app.handle().clone();
                main.on_window_event(move |event| {
                    if matches!(
                        event,
                        WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
                    ) {
                        for (label, settings) in handle.webview_windows() {
                            if is_settings_label(&label) {
                                let _ = settings.close();
                            }
                        }
                    }
                });
            }

            // ====================================================================
            // T2.1: 启动 Python Sidecar（TDSF Agent 引擎桥接）
            // ====================================================================
            // Sidecar 运行目标:
            //   - 发布模式: <resource_dir>/sidecar/tdsf-sidecar/tdsf-sidecar.exe
            //     （PyInstaller onedir，由 tauri.conf.json bundle.resources 分发）
            //   - dev 模式: <workspace>/tdsf-terminal-agent-clone/src-tauri/sidecar/main.py
            //     由系统 python 解释器运行
            let sidecar_script = locate_sidecar_script(_app);
            log::info!("[setup] sidecar script path: {:?}", sidecar_script);

            let sidecar_manager = sidecar::SidecarManager::new(sidecar_script);
            let app_handle = _app.handle().clone();
            let sidecar_manager_for_setup = sidecar_manager.clone();
            tauri::async_runtime::spawn(async move {
                sidecar_manager_for_setup
                    .set_app_handle(app_handle)
                    .await;

                // 启动 restart loop（监听 exit_watcher_task 的重启信号）
                // 必须在 start() 之前启动，否则首次崩溃时 restart_tx 还未设置
                sidecar_manager_for_setup.start_restart_loop().await;

                // 启动 Sidecar（不阻塞 setup，后台 spawn）
                // 失败时通过 Tauri event 通知前端
                if let Err(e) = sidecar_manager_for_setup.start().await {
                    log::error!("[setup] sidecar start failed: {}", e);
                } else {
                    log::info!("[setup] sidecar started successfully");
                }
            });

            // 注册到 Tauri State（前端可通过 invoke('sidecar_status') 调用）
            // SidecarManager 已实现 Clone（内部所有字段都是 Arc），Tauri State 内部会 Arc 包装
            _app.manage(sidecar_manager);

            Ok(())
        })
        .manage(pty::PtyState::default())
        .manage(shell::ShellState::default())
        .manage(secrets::SecretsState::default())
        .manage(fs::watch::FsWatchState::default())
        .manage(history::HistoryState::default())
        .manage(lsp::LspState::default())
        .manage(fs::grep::ContentSearchState::default())
        // TDSF (P4-T4.1): SSH 远程资源管理器全局状态 (sessions + sftp_sessions 缓存)
        .manage(ssh::SshState::default())
        .manage({
            let registry = workspace::WorkspaceRegistry::default();
            workspace::bootstrap_registry(&registry);
            if let Some(ref launch_dir) = cli_dir {
                let _ = registry.authorize(launch_dir);
            }
            registry
        })
        .manage({
            let targets = LaunchTargets::default();
            // 配置文件里第一扇窗的 label 就是默认的 "main"。
            targets.seed("main", launch);
            targets
        })
        .invoke_handler(tauri::generate_handler![
            fs_backend::commands::fsb_list,
            fs_backend::commands::fsb_read,
            fs_backend::commands::fsb_write,
            fs_backend::commands::fsb_rename,
            fs_backend::commands::fsb_delete,
            fs_backend::commands::fsb_mkdir,
            fs_backend::commands::fsb_stat,
            fs_backend::commands::fsb_capabilities,
            pty::pty_open,
            pty::pty_write,
            // TDSF B2 (2026-08-29): 可视教学打字机（human_type pump 双端）
            pty::pty_write_human,
            pty::pty_resize,
            pty::pty_close,
            pty::pty_close_all,
            pty::pty_has_foreground_process,
            pty::pty_has_foreground_job,
            pty::pty_shell_name,
            pty::pty_list_shells,
            // P0-2: 注册 shell history 读取命令（命令预测历史匹配层依赖）
            shell_history::read_shell_history,
            fs::tree::list_subdirs,
            fs::tree::fs_read_dir,
            fs::file::fs_read_file,
            fs::file::fs_write_file,
            fs::file::fs_stat,
            fs::file::fs_canonicalize,
            fs::mutate::fs_create_file,
            fs::mutate::fs_create_dir,
            fs::mutate::fs_rename,
            fs::mutate::fs_delete,
            fs::mutate::fs_copy,
            fs::watch::fs_watch_add,
            fs::watch::fs_watch_remove,
            lsp::lsp_detect,
            lsp::lsp_host_pid,
            lsp::lsp_resolve_root,
            lsp::lsp_spawn,
            lsp::lsp_send,
            lsp::lsp_kill,
            lsp::lsp_kill_all,
            fs::search::fs_search,
            fs::search::fs_list_files,
            fs::grep::fs_grep,
            fs::grep::fs_grep_interactive,
            fs::grep::fs_glob,
            git::commands::git_resolve_repo,
            git::commands::git_panel_snapshot,
            git::commands::git_status,
            git::commands::git_diff,
            git::commands::git_diff_content,
            git::commands::git_stage,
            git::commands::git_unstage,
            git::commands::git_discard,
            git::commands::git_commit,
            git::commands::git_fetch,
            git::commands::git_pull_ff_only,
            git::commands::git_push,
            git::commands::git_log,
            git::commands::git_show_commit,
            git::commands::git_commit_files,
            git::commands::git_commit_file_diff,
            git::commands::git_remote_url,
            git::commands::git_list_branches,
            git::commands::git_checkout_branch,
            shell::shell_run_command,
            shell::shell_session_open,
            shell::shell_session_run,
            shell::shell_session_close,
            shell::shell_bg_spawn,
            shell::shell_bg_logs,
            shell::shell_bg_kill,
            shell::shell_bg_list,
            workspace::wsl_list_distros,
            workspace::wsl_default_distro,
            workspace::wsl_home,
            workspace::workspace_authorize,
            workspace::workspace_current_dir,
            get_launch_dir,
            get_launch_files,
            open_settings_window,
            agent::agent_enable_hooks,
            agent::agent_hooks_status,
            secrets::secrets_get,
            secrets::secrets_set,
            secrets::secrets_delete,
            secrets::secrets_get_all,
            net::lm_ping,
            net::ai_http_request,
            net::ai_http_stream,
            history::history_suggest,
            history::history_commands,
            history::history_record,
            history::history_list,
            // T2.1: Python Sidecar 管理 + IPC 协议层
            sidecar::sidecar_start,
            sidecar::sidecar_stop,
            sidecar::sidecar_restart,
            sidecar::sidecar_status,
            // TDSF P2-3: Sidecar 日志查看 (前端设置页调用)
            sidecar::sidecar_logs,
            sidecar::sidecar_logs_clear,
            ipc::ipc_invoke,
            ipc::ipc_notify,
            // 命令实现与"便于前端记忆的别名"注释一直在，但从未进这张表 ——
            // 于是 sidecar-bridge.getStatus() 运行时必报 "Command ipc_status not found"
            // （2026-09-19 被 #67 真机探针当场撞出，src/lib/tauri-command-registry.test.ts 现在盯着这类洞）
            ipc::ipc_status,
            // TDSF 2026-08-28 (B1-F0): 前端回传终端 scrollback（sidecar 反向 RPC 响应通道）
            sidecar::sidecar_scrollback_response,
            sidecar::sidecar_visible_terminal_response,
            // TDSF (P4-T4.1): SSH 远程资源管理器 (russh 0.61 + SFTP)
            // ssh_*: SSH 连接/PTY 读写/窗口调整/断开/状态查询/TOFU 主机审批
            // sftp_*: 远程文件 list/stat/read/write/mkdir/remove/rename
            ssh::ssh_connect,
            ssh::ssh_write,
            ssh::ssh_write_human,
            ssh::ssh_resize,
            ssh::ssh_disconnect,
            ssh::ssh_status,
            ssh::ssh_approve_host,
            ssh::sftp_list,
            ssh::sftp_stat,
            ssh::sftp_read,
            ssh::sftp_write,
            ssh::sftp_mkdir,
            ssh::sftp_remove,
            ssh::sftp_rename,
            // TDSF: SSH 测试连接 + 凭据持久化 (永久保存密钥 + 自动登录)
            ssh::ssh_test,
            // TDSF P0-D (2026-07-30): SSH exec 命令执行 (运维 Agent 用)
            // 复用 Handle 开 channel.exec(),返回 {ok, output, stderr, exit_code, duration}
            ssh::ssh_command,
            // TDSF P2 #42 (2026-09-01): SSH 会话枚举详情 (agent 多主机运维 +
            // sidecar 反向路由 "ssh_status" 数据源; ssh_status 的富化版)
            ssh::ssh_sessions_detail,
            // TDSF P2 #23 (2026-08-11): SSH 隧道与端口转发
            // 本地端口转发: start (校验会话 + 端口占用) / stop / list
            ssh::tunnel_start,
            ssh::tunnel_stop,
            ssh::tunnel_list,
            ssh::credentials::ssh_credentials_save,
            ssh::credentials::ssh_credentials_list,
            ssh::credentials::ssh_credentials_delete,
            ssh::credentials::ssh_credentials_touch,
            // TDSF: carapace 参数补全 (终端参数阶段动态候选, 失败/超时静默降级空候选)
            param_complete::param_complete,
            param_complete::carapace_linux_path,
            param_complete::sftp_upload_file,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            match event {
                // Servers exit on stdin EOF, but destructors are not guaranteed
                // on process exit; kill explicitly.
                tauri::RunEvent::Exit => {
                    if let Some(state) = app.try_state::<lsp::LspState>() {
                        state.kill_all();
                    }
                    // T2.1: 优雅退出 Python Sidecar
                    if let Some(sidecar) = app.try_state::<sidecar::SidecarManager>() {
                        let sidecar = sidecar.inner().clone();
                        tauri::async_runtime::block_on(async move {
                            let _ = sidecar.stop().await;
                        });
                    }
                }
                // macOS delivers "Open With" files here, not as argv (cold and
                // warm start, several at once). Seed the drain-once state and
                // emit; canonicalize so the /tmp -> /private/tmp symlink can't
                // defeat openFileTab's path dedupe against a CLI launch.
                #[cfg(target_os = "macos")]
                tauri::RunEvent::Opened { urls } => {
                    let entries = urls
                        .iter()
                        .filter_map(|u| u.to_file_path().ok())
                        .filter_map(|p| std::fs::canonicalize(p).ok())
                        .filter(|p| p.is_file())
                        .map(LaunchEntry::File)
                        .collect();
                    let target = resolve_launch_target(entries);
                    if target.files.is_empty() {
                        return;
                    }
                    if let Some(dir) = &target.dir {
                        if let Some(registry) = app.try_state::<workspace::WorkspaceRegistry>() {
                            let _ = registry.authorize(dir);
                        }
                    }
                    // 冷启动时前端还没挂载，先把目标按 label 存着让它自取；
                    // 暖启动时下面的事件直接送进已经跑着的那扇窗。
                    if let Some(state) = app.try_state::<LaunchTargets>() {
                        state.seed("main", target.clone());
                    }
                    let _ = app.emit("tdsf:open-file", target.files);
                }
                _ => {}
            }
        });
}

#[cfg(test)]
mod settings_label_tests {
    use super::{is_settings_label, next_settings_label};

    #[test]
    fn fresh_app_uses_base_label() {
        assert_eq!(next_settings_label(&["main".into()]), "settings");
    }

    #[test]
    fn zombie_base_label_falls_back_to_dash_one() {
        let existing = vec!["main".into(), "settings".into()];
        assert_eq!(next_settings_label(&existing), "settings-1");
    }

    #[test]
    fn multiple_zombies_pick_next_free_suffix() {
        let existing = vec![
            "main".into(),
            "settings".into(),
            "settings-1".into(),
            "settings-2".into(),
        ];
        assert_eq!(next_settings_label(&existing), "settings-3");
    }

    #[test]
    fn label_matcher_accepts_base_and_suffixed_only() {
        assert!(is_settings_label("settings"));
        assert!(is_settings_label("settings-1"));
        assert!(is_settings_label("settings-42"));
        assert!(!is_settings_label("main"));
        assert!(!is_settings_label("settingsx"));
    }
}

#[cfg(test)]
mod launch_target_tests {
    use super::{resolve_launch_target, LaunchEntry, LaunchTarget};
    use std::path::PathBuf;

    #[test]
    fn no_entries_resolves_to_empty() {
        assert_eq!(resolve_launch_target(vec![]), LaunchTarget::default());
    }

    #[test]
    fn dir_arg_sets_workspace_and_opens_nothing() {
        let out = resolve_launch_target(vec![LaunchEntry::Dir(PathBuf::from("/home/u/proj"))]);
        assert_eq!(out.dir.as_deref(), Some("/home/u/proj"));
        assert!(out.files.is_empty());
    }

    #[test]
    fn file_arg_opens_file_and_uses_parent_as_workspace() {
        let out =
            resolve_launch_target(vec![LaunchEntry::File(PathBuf::from("/home/u/proj/main.rs"))]);
        assert_eq!(out.dir.as_deref(), Some("/home/u/proj"));
        assert_eq!(out.files, vec!["/home/u/proj/main.rs".to_string()]);
    }

    #[test]
    fn multiple_files_all_open_and_first_parent_wins() {
        let out = resolve_launch_target(vec![
            LaunchEntry::File(PathBuf::from("/a/one.txt")),
            LaunchEntry::File(PathBuf::from("/b/two.txt")),
        ]);
        assert_eq!(out.dir.as_deref(), Some("/a"));
        assert_eq!(
            out.files,
            vec!["/a/one.txt".to_string(), "/b/two.txt".to_string()]
        );
    }

    #[test]
    fn explicit_dir_takes_precedence_over_file_parent() {
        let out = resolve_launch_target(vec![
            LaunchEntry::Dir(PathBuf::from("/workspace")),
            LaunchEntry::File(PathBuf::from("/other/x.rs")),
        ]);
        assert_eq!(out.dir.as_deref(), Some("/workspace"));
        assert_eq!(out.files, vec!["/other/x.rs".to_string()]);
    }
}

#[cfg(test)]
mod main_window_tests {
    use super::{
        first_main_label, is_main_label, launch_target_from_args, next_main_label,
        plan_second_launch, LaunchTarget, LaunchTargets, SecondLaunch,
    };

    #[test]
    fn first_extra_window_is_labelled_main_2() {
        assert_eq!(next_main_label(&["main".to_string()]), "main-2");
    }

    #[test]
    fn extra_window_labels_count_up() {
        let existing = vec!["main".to_string(), "main-2".to_string()];
        assert_eq!(next_main_label(&existing), "main-3");
    }

    #[test]
    fn occupied_numbered_label_is_not_reused() {
        let existing = vec!["main".to_string(), "main-2".to_string(), "main-3".to_string()];
        assert_eq!(next_main_label(&existing), "main-4");
    }

    #[test]
    fn settings_labels_are_not_main_windows() {
        assert_eq!(next_main_label(&["settings-2".to_string()]), "main");
        assert!(!is_main_label("settings"));
        assert!(!is_main_label("mainx"));
        assert!(!is_main_label("main-"));
        assert!(is_main_label("main"));
        assert!(is_main_label("main-7"));
    }

    /// 名字只写**真测得到**的部分：旗标过滤在这份夹具里考不到（理由见函数体注释），
    /// 所以不把 flags 挂进名字里冒充覆盖。
    #[test]
    fn handoff_argv_skips_exe_path_and_classifies_targets() {
        let root = std::env::temp_dir().join(format!("tdsf-launch-{}", std::process::id()));
        let proj = root.join("proj");
        std::fs::create_dir_all(&proj).expect("create temp proj");
        let file = proj.join("notes.md");
        std::fs::write(&file, "x").expect("write temp file");

        let target = launch_target_from_args(vec![
            std::env::current_exe()
                .expect("exe path")
                .display()
                .to_string(),
            "--flagged".to_string(),
            proj.display().to_string(),
            file.display().to_string(),
        ]);

        // 被测的是 argv 语义：跳过 args[0]（那是那个进程自己的 exe 路径）、目录与文件分类。
        // 期望值必须走**同一条** canonicalize → to_canon 链路：实现里对每个候选都 canonicalize，
        // 而 macOS 的 `env::temp_dir()` 落在 `/var` 之后（`/var` → `/private/var` 是符号链接）、
        // CI 上的 Windows 临时目录也可能穿过 junction ⇒ 拿原始路径字符串去比，
        // 在这些机器上会**假红**（Linux 的 /tmp 不是链接，所以只有它绿；mac/windows 同一条都红过）。
        //
        // 一条测不到的诚实记账：那条 `!starts_with('-')` 的旗标过滤在这里**考不到** ——
        // 要考它得给一个"以 `-` 开头且盘上存在"的参数，只有相对路径做得到，
        // 而相对路径按进程 CWD 解析，测试里动 CWD 会打架。`--flagged` 不存在，
        // 本来就会被 `canonicalize(...).ok()` 丢掉 ⇒ 把 filter 整段删掉这里照样绿。
        // 别以为函数名里写了 flags 就测过了。
        let canon = |p: &std::path::Path| {
            super::fs::to_canon(std::fs::canonicalize(p).expect("canonicalize temp entry"))
        };
        assert_eq!(target.dir.as_deref(), Some(canon(&proj).as_str()));
        assert_eq!(target.files, vec![canon(&file)]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn each_window_drains_only_its_own_target() {
        let targets = LaunchTargets::default();
        targets.seed(
            "main",
            super::LaunchTarget {
                dir: Some("/a".into()),
                files: vec!["/a/one.txt".into()],
            },
        );
        targets.seed(
            "main-2",
            super::LaunchTarget {
                dir: Some("/b".into()),
                files: vec![],
            },
        );

        assert_eq!(targets.take_dir("main").as_deref(), Some("/a"));
        // drained: an HMR re-mount in the same window must not re-open folder /a
        assert_eq!(targets.take_dir("main"), None);
        assert_eq!(targets.take_dir("main-2").as_deref(), Some("/b"));
        assert_eq!(targets.take_files("main"), vec!["/a/one.txt".to_string()]);
        assert!(targets.take_files("main").is_empty());
        assert!(targets.take_files("never-seeded").is_empty());
    }

    #[test]
    fn discard_rolls_back_a_window_that_failed_to_build() {
        let targets = LaunchTargets::default();
        targets.seed(
            "main-2",
            super::LaunchTarget {
                dir: Some("/b".into()),
                files: vec![],
            },
        );
        targets.discard("main-2");
        assert_eq!(targets.take_dir("main-2"), None);
    }

    // ---- #166 ②：二次启动点快捷方式聚焦已有窗口，不再多开一扇 ----

    /// 正向配对：纯启动（argv 里没有打开目标）时**确实**要指到已有的那扇主窗。
    /// 下面两条"不该开新窗/该开新窗"的判据全靠这条撑着 —— 要是 `first_main_label`
    /// 永远返回 None，负向那条会假绿。
    #[test]
    fn plain_relaunch_surfaces_the_window_that_is_open() {
        let existing = vec!["settings".to_string(), "main".to_string()];
        assert_eq!(
            plan_second_launch(LaunchTarget::default(), &existing),
            SecondLaunch::Surface("main".to_string())
        );
    }

    #[test]
    fn relaunch_with_an_open_target_still_gets_its_own_window() {
        let existing = vec!["main".to_string()];
        let with_dir = LaunchTarget {
            dir: Some("/proj".into()),
            files: vec![],
        };
        assert_eq!(
            plan_second_launch(with_dir.clone(), &existing),
            SecondLaunch::Open(with_dir)
        );

        // 只带文件（macOS 上 dir 来自文件的父目录，这里手工构造同一形状）也算目标
        let with_files = LaunchTarget {
            dir: None,
            files: vec!["/proj/a.txt".into()],
        };
        assert_eq!(
            plan_second_launch(with_files.clone(), &existing),
            SecondLaunch::Open(with_files)
        );
    }

    /// 没有主窗可指时（只有设置窗还开着）必须退回"开一扇"，否则这次启动就无声消失。
    #[test]
    fn relaunch_with_nothing_to_surface_builds_a_window() {
        let existing = vec!["settings".to_string()];
        assert_eq!(
            plan_second_launch(LaunchTarget::default(), &existing),
            SecondLaunch::Open(LaunchTarget::default())
        );
    }

    #[test]
    fn surface_target_prefers_base_label_then_lowest_number() {
        assert_eq!(
            first_main_label(&["main".to_string(), "main-2".to_string()]).as_deref(),
            Some("main")
        );
        // 基名那扇已经关了（关窗即销毁，进程还在是因为还有别的窗）→ 取编号最小的
        assert_eq!(
            first_main_label(&["main-3".to_string(), "main-2".to_string()]).as_deref(),
            Some("main-2")
        );
        assert_eq!(
            first_main_label(&["settings".to_string(), "main-10".to_string(), "main-9".to_string()])
                .as_deref(),
            Some("main-9")
        );
        // 不是主窗的名字一律不算（"mainx" 曾经被 next_main_label 那条测试点名过）
        assert_eq!(
            first_main_label(&["mainx".to_string(), "settings-2".to_string()]),
            None
        );
        assert_eq!(first_main_label(&[]), None);
    }
}

/// 定位 Python Sidecar 运行目标
///
/// 查找顺序:
/// 1. 发布模式: <resource_dir>/sidecar/tdsf-sidecar/tdsf-sidecar.exe（PyInstaller
///    onefile 打包产物, 由 tauri.conf.json bundle.resources 分发, 安装后位于程序
///    资源目录; 便携/手动部署布局则位于 exe 同目录）
/// 2. 开发模式: <workspace_root>/sidecar/main.py（**永远走 python 脚本**——
///    tauri dev 构建会把 bundle.resources 复制到 target/debug, 若不跳过探测,
///    dev 会误用打包 exe: 冷启动慢 + 数据目录变 %APPDATA% 读不到项目根
///    .tdsf-data/llm_config.json 等配置）
// dev 特性下发布模式探测代码不执行 (见下方 #[cfg(dev)] 块提前 return),
// app 参数与后续 candidates 均不可达——clippy 只在 dev 构建时豁免这两项
#[cfg_attr(dev, allow(unreachable_code, unused_variables))]
fn locate_sidecar_script(app: &tauri::App) -> PathBuf {
    #[cfg(dev)]
    {
        // TDSF 2026-08-12 诊断钩子: TDSF_SIDECAR_SCRIPT 环境变量可覆盖 dev 脚本路径,
        // 用于 mock 验证（如 sidecar/mock_deadlock.py 模拟心跳死锁）。默认走 main.py。
        if let Ok(override_script) = std::env::var("TDSF_SIDECAR_SCRIPT") {
            let override_path = PathBuf::from(override_script);
            if override_path.exists() {
                log::info!("[setup] dev mode: TDSF_SIDECAR_SCRIPT override {:?}", override_path);
                return override_path;
            }
            log::warn!(
                "[setup] dev mode: TDSF_SIDECAR_SCRIPT={:?} not found, fallback to main.py",
                override_path
            );
        }
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dev_script = manifest_dir.join("sidecar").join("main.py");
        log::info!("[setup] dev mode: using python script {:?}", dev_script);
        return dev_script;
    }

    // 发布模式: 打包 sidecar exe 的两个候选位置
    //   - <resource_dir>/sidecar/tdsf-sidecar/tdsf-sidecar.exe (安装后, bundle 信息 patch
    //     使 resource_dir = <install>/resources)
    //   - <exe_dir>/sidecar/tdsf-sidecar/tdsf-sidecar.exe (便携/手动部署布局)
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(resource_dir) = app.path().resource_dir() {
        candidates.push(
            resource_dir
                .join("sidecar")
                .join("tdsf-sidecar")
                .join("tdsf-sidecar.exe"),
        );
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(
                exe_dir
                    .join("sidecar")
                    .join("tdsf-sidecar")
                    .join("tdsf-sidecar.exe"),
            );
        }
    }
    for packaged in candidates {
        if packaged.exists() {
            log::info!("[setup] packaged sidecar exe found: {:?}", packaged);
            return packaged;
        }
    }
    // 开发模式: sidecar 目录直接位于 src-tauri/sidecar/（与 Cargo.toml 同级）
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir.join("sidecar").join("main.py")
}

/// #71（2026-09-23）：落盘日志必须钉住"不删历史 + 时间戳按本地"。
///
/// tauri-plugin-log 的默认值是 `max_file_size=40_000` + `KeepOne`，
/// 而 `KeepOne` 的 rotate 分支直接 `fs::remove_file` —— 没有归档文件。
/// SSH exec 每次调用打 4~6 条 INFO，40KB 只够两三分钟，
/// 于是 `rust.log` 变成一块不断被抹掉的短时内存：
/// #113① 要拿 Rust 侧 `[ssh]` 与转发的 `[python]` 对同一条时间线，
/// 每次都只能看到"上次被删之后"的残段。
/// 另外默认时区是 UTC，而 `[python]` 行的正文是 Python 打的本地时间，
/// 同一瞬间外内两层差 8 小时，肉眼对账必然算错。
///
/// 这三条都在 Builder 上一行配好，没有可单测的纯函数，
/// 所以按仓库既有做法（静态扫描 + 正向锚点）把配置钉成门禁：
/// 谁把它们删回默认值，这里就红。
#[cfg(test)]
mod rust_log_rotation_tests {
    /// 返回 `[ssh]` 落盘那个 Builder 的源码片段（从构造到 `.build(),`）。
    ///
    /// 只保留代码行：注释里会解释"默认值为什么会毁掉排障"，
    /// 那些字样（如 KeepOne）不能算进断言。
    fn log_plugin_block() -> String {
        let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs"))
            .expect("读取 src/lib.rs");
        let start = src
            .find("tauri_plugin_log::Builder::new()")
            .expect("找不到 tauri_plugin_log::Builder::new()");
        let end = src[start..]
            .find(".build(),")
            .map(|i| start + i)
            .expect("找不到 Builder 的 .build(),");
        src[start..end]
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 把 `max_file_size(4 * 1024 * 1024)` 这类表达式算成字节数。
    fn parse_bytes(expr: &str) -> u128 {
        expr.split('*')
            .map(|part| {
                part.trim()
                    .replace('_', "")
                    .parse::<u128>()
                    .unwrap_or_else(|_| panic!("无法解析字节数字面量: {part}"))
            })
            .product()
    }

    #[test]
    fn folder_target_anchor_is_the_block_being_scanned() {
        // 正向锚点：证明扫描命中的是真正的落盘 target，而不是"没匹配到所以全绿"。
        let block = log_plugin_block();
        assert!(block.contains("TargetKind::Folder"), "Folder target 不见了");
        assert!(block.contains("rust.log"), "落盘文件名不是 rust.log");
    }

    #[test]
    fn max_file_size_is_pinned_far_above_the_40kb_default() {
        let block = log_plugin_block();
        let at = block
            .find("max_file_size(")
            .expect("max_file_size 未显式配置 —— 会退回默认 40_000，日志每几分钟被清空一次");
        let expr = &block[at + "max_file_size(".len()..];
        let expr = &expr[..expr.find(')').expect("max_file_size 参数未闭合")];
        // 默认值 40_000 只差一个数量级都不到，钉到 ≥1MB 才留得住一轮排障。
        assert!(
            parse_bytes(expr) >= 1024 * 1024,
            "max_file_size 太小（{expr}），历史仍会被频繁切掉"
        );
    }

    #[test]
    fn rotation_keeps_archives_instead_of_deleting() {
        let block = log_plugin_block();
        assert!(
            block.contains("rotation_strategy("),
            "rotation_strategy 未显式配置 —— 默认 KeepOne 会直接删掉旧日志"
        );
        assert!(
            block.contains("KeepSome(") || block.contains("KeepAll"),
            "rotation_strategy 必须保留归档（KeepSome/KeepAll）"
        );
        assert!(
            !block.contains("KeepOne"),
            "rotation_strategy 仍是 KeepOne —— 该分支会 fs::remove_file 删除历史"
        );
    }

    #[test]
    fn timestamps_use_local_timezone_to_match_forwarded_python_lines() {
        let block = log_plugin_block();
        assert!(
            block.contains("UseLocal"),
            "timezone_strategy 未设为 UseLocal —— 默认 UTC 与 [python] 正文的本地时间差 8 小时"
        );
    }
}
