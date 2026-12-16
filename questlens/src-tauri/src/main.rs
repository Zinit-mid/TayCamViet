#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use questlens_core::Page;
use tauri::{
    menu::MenuBuilder,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};
use tay_cam_viet::Controller;

#[tauri::command]
fn open_controller(state: tauri::State<'_, Controller>) -> Result<bool, String> {
    state
        .launch()
        .map_err(|e| format!("Không mở được TayCamViet.exe trong thư mục QuestLens. {e}"))
}

#[tauri::command]
fn minimize_to_tray(window: tauri::WebviewWindow) -> tauri::Result<()> {
    window.destroy()
}

fn show(app: &tauri::AppHandle, id: &str) -> tauri::Result<()> {
    if Page::from_menu(id).is_none() {
        return Ok(());
    }
    let window = if let Some(w) = app.get_webview_window("main") {
        w.emit("navigate", id)?;
        w
    } else {
        let mut config = app.config().app.windows[0].clone();
        config.url = tauri::WebviewUrl::App(format!("index.html?tab={id}").into());
        tauri::WebviewWindowBuilder::from_config(app, &config)?.build()?
    };
    window.show()?;
    window.unminimize()?;
    window.set_focus()
}
fn main() {
    tauri::Builder::default()
        .manage(Controller::default())
        .invoke_handler(tauri::generate_handler![open_controller, minimize_to_tray])
        .setup(|app| {
            let menu = MenuBuilder::new(app)
                .text("home", "Mở QuestLens")
                .text("controller", "Tay Cầm Việt")
                .text("settings", "Cài đặt")
                .separator()
                .text("exit", "Thoát QuestLens")
                .build()?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("QuestLens")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    let id = event.id().as_ref();
                    if id == "exit" {
                        app.exit(0)
                    } else if let Err(err) = show(app, id) {
                        eprintln!("{err}")
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        }
                    ) {
                        let _ = show(tray.app_handle(), "home");
                    }
                })
                .build(app)?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Không thể khởi động QuestLens")
        .run(|_, event| {
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit()
            }
        });
}
