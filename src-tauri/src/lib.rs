mod state;
mod http;
mod commands;
mod menu;

use commands::{make_http_request, parse_form_data_command};
use tauri::{AppHandle, Manager, PhysicalPosition, Runtime, TitleBarStyle, WebviewUrl, WebviewWindowBuilder};

#[tauri::command]
fn open_settings(app: AppHandle) -> tauri::Result<()> {
    show_settings(app)
}

#[tauri::command]
fn reveal_settings(app: AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("settings") {
        window.show()?;
        window.set_focus()?;
    }

    Ok(())
}

pub fn show_settings<R: Runtime>(app: AppHandle<R>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("settings") {
        return window.set_focus();
    }

    WebviewWindowBuilder::new(
        &app,
        "settings",
        WebviewUrl::App("index.html?window=settings".into()),
    )
    .title("Settings")
    .inner_size(800.0, 600.0)
    .min_inner_size(600.0, 450.0)
    .center()
    .decorations(true)
    .transparent(true)
    .hidden_title(true)
    .title_bar_style(TitleBarStyle::Overlay)
    .traffic_light_position(PhysicalPosition::new(15, 20))
    .visible(false)
    .build()?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            menu::init(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            make_http_request,
            parse_form_data_command,
            open_settings,
            reveal_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
