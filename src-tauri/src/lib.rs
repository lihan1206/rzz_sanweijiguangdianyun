mod cloud;
mod commands;
mod io;
mod processing;

use commands::AppState;
use std::sync::Mutex;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .manage(AppState {
            cloud: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_file_dialog,
            commands::save_file_dialog,
            commands::load_file,
            commands::denoise_cloud,
            commands::downsample_cloud,
            commands::slice_cloud,
            commands::export_file,
            commands::get_cloud_info,
            commands::get_point_data_for_rendering,
            commands::generate_sample_cloud,
        ])
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("启动失败: {:?}", e);
            std::process::exit(1);
        });
}
