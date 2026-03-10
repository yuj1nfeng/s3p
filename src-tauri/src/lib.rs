mod commands;
mod s3_client;
mod types;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            // 连接管理
            commands::add_connection,
            commands::remove_connection,
            commands::list_connections,
            commands::test_connection,
            commands::update_connection,

            // S3 操作
            commands::list_buckets,
            commands::list_objects,
            commands::upload_file,
            commands::download_file,
            commands::delete_object,
            commands::create_bucket,
            commands::delete_bucket,
            commands::get_file_url,

            // 文件传输
            commands::transfer_file,
            commands::sync_files,

            // 系统功能
            commands::open_in_finder,
            commands::get_system_info,
        ])
        .setup(|app| {
            // 初始化应用
            log::info!("S3P 应用启动");
            log::info!("可用窗口：{:?}", app.webview_windows());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
