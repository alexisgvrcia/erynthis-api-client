mod state;
mod http;
mod commands;
mod menu;

use commands::{make_http_request, parse_form_data_command};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            menu::init(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![make_http_request, parse_form_data_command])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
