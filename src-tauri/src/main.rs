#![windows_subsystem = "windows"]
use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--hidden"])))
        .setup(|app| {
            let _ = app.autolaunch().enable();
            if std::env::args().any(|a| a == "--hidden") {
                app.get_webview_window("main").unwrap().hide()?;
            }
            let show = MenuItem::with_id(app, "show", "Open MyNote", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&Menu::with_items(app, &[&show, &quit])?)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "quit" => app.exit(0),
                    _ => { let w = app.get_webview_window("main").unwrap(); let _ = w.show(); let _ = w.set_focus(); }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|w, e| if let WindowEvent::CloseRequested { api, .. } = e {
            api.prevent_close();
            let _ = w.hide();
        })
        .run(tauri::generate_context!())
        .expect("failed to run");
}
