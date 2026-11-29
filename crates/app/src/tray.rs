//! Menu-bar / system-tray front-end.
//!
//! * **macOS:** a status item in the top-right menu bar (no dock icon — the app
//!   runs as an "accessory").
//! * **Windows:** a system-tray icon.
//!
//! The menu lets you start the server or client, jump to the settings +
//! monitor-manager file, and quit. The heavy GUI event loop lives here and on
//! macOS must own the main thread, so the actual server/client run in spawned
//! threads.

#![cfg(feature = "tray")]

use std::path::PathBuf;

use tao::event::Event;
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};

use crate::config::Config;

/// Messages pumped into the tao event loop.
enum UserEvent {
    Menu(MenuEvent),
    /// 后台配对线程更新菜单第一行的状态文字
    Status(String),
}

/// 同一时间只允许一个配对线程 避免重复点开始时抢同一个端口
static PAIRING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Launch the tray/menu-bar app. Blocks running the event loop.
pub fn run() -> anyhow::Result<()> {
    let config_path = Config::default_path();

    let event_loop = build_event_loop();

    // Forward menu events into the loop so it wakes without busy-polling.
    let proxy = event_loop.create_proxy();
    let status_proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(move |event| {
        let _ = proxy.send_event(UserEvent::Menu(event));
    }));

    // Menu items — ids captured so we can match clicks.
    let item_status = MenuItem::new("ShareCursor  空闲", false, None);
    let item_start = MenuItem::new("开始  查找并连接另一台电脑", true, None);
    let item_settings = MenuItem::new("设置和显示器排列", true, None);
    let item_quit = MenuItem::new("退出 ShareCursor", true, None);

    let id_start = item_start.id().clone();
    let id_settings = item_settings.id().clone();
    let id_quit = item_quit.id().clone();

    let menu = Menu::new();
    menu.append(&item_status)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&item_start)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&item_settings)?;
    menu.append(&PredefinedMenuItem::separator())?;
    menu.append(&item_quit)?;

    // Behave like a background service: if the config already says which side
    // this machine is, start it automatically so the user doesn't have to click
    // Start every login. Without a role, wait for a menu choice.
    // One button, one behaviour: auto-pair (role in the config only decides who
    // listens; control is symmetric either way). Starts immediately on launch.
    // 第一次运行还没有配置 自动打开设置窗口 保存后配对线程会自动开始
    if !config_path.exists() {
        open_settings(&config_path);
    }
    spawn_pair(status_proxy.clone(), config_path.clone());

    // The tray icon must be created after the loop starts on macOS, so we build
    // it lazily on the first `Init` event and keep it alive here (RAII).
    let mut _tray = None;
    let menu_holder = menu;

    event_loop.run(move |event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(tao::event::StartCause::Init) => {
                let icon = brand_icon();
                match TrayIconBuilder::new()
                    .with_tooltip("ShareCursor  低延迟键鼠共享")
                    .with_menu(Box::new(menu_holder.clone()))
                    .with_icon(icon)
                    .build()
                {
                    Ok(t) => _tray = Some(t),
                    Err(e) => {
                        eprintln!("failed to create tray icon: {e}");
                        *control_flow = ControlFlow::Exit;
                    }
                }
            }
            Event::UserEvent(UserEvent::Status(text)) => {
                item_status.set_text(text);
            }
            Event::UserEvent(UserEvent::Menu(ev)) => {
                if ev.id == id_quit {
                    *control_flow = ControlFlow::Exit;
                } else if ev.id == id_start {
                    spawn_pair(status_proxy.clone(), config_path.clone());
                } else if ev.id == id_settings {
                    open_settings(&config_path);
                }
            }
            _ => {}
        }
    });
}

#[cfg(target_os = "macos")]
fn build_event_loop() -> tao::event_loop::EventLoop<UserEvent> {
    use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    // Accessory = menu-bar app with no dock icon.
    event_loop.set_activation_policy(ActivationPolicy::Accessory);
    event_loop
}

#[cfg(not(target_os = "macos"))]
fn build_event_loop() -> tao::event_loop::EventLoop<UserEvent> {
    EventLoopBuilder::<UserEvent>::with_user_event().build()
}

/// Zero-config auto-pairing in the background (find the peer + connect).
/// 还没有配置文件时先等用户在设置窗口里保存 再开始配对
fn spawn_pair(proxy: tao::event_loop::EventLoopProxy<UserEvent>, config_path: PathBuf) {
    use std::sync::atomic::Ordering;
    if PAIRING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let status = |text: &str| {
            let _ = proxy.send_event(UserEvent::Status(format!("ShareCursor  {text}")));
        };
        if !config_path.exists() {
            status("请先在设置里填写配对码并保存");
            while !config_path.exists() {
                std::thread::sleep(std::time::Duration::from_secs(1));
            }
            // 等设置窗口把文件写完
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        status("正在配对");
        if let Err(e) = crate::run::pair() {
            eprintln!("pairing error: {e}");
            status("配对出错  点开始重试");
        }
        PAIRING.store(false, Ordering::SeqCst);
    });
}

/// Open the visual settings window (a separate `sharecursor settings` process,
/// so it has its own event loop). Falls back to opening the config file.
fn open_settings(path: &PathBuf) {
    if let Ok(exe) = std::env::current_exe() {
        if std::process::Command::new(&exe)
            .arg("settings")
            .spawn()
            .is_ok()
        {
            return;
        }
    }
    // Fallback: create + open the raw config file.
    if !path.exists() {
        let _ = Config::example().save(path);
    }
    let _ = open_path(path);
}

#[cfg(target_os = "macos")]
fn open_path(path: &PathBuf) -> std::io::Result<()> {
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .map(|_| ())
}

#[cfg(target_os = "windows")]
fn open_path(path: &PathBuf) -> std::io::Result<()> {
    std::process::Command::new("explorer")
        .arg(path)
        .spawn()
        .map(|_| ())
}

#[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
fn open_path(path: &PathBuf) -> std::io::Result<()> {
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
}

/// The ShareCursor brand icon (a blue cursor-click glyph) — pre-rendered to raw
/// 64×64 RGBA and embedded so we ship no image files or SVG renderer.
fn brand_icon() -> Icon {
    const S: u32 = 64;
    let rgba = include_bytes!("tray_icon_64.rgba").to_vec();
    Icon::from_rgba(rgba, S, S).expect("valid rgba icon")
}
