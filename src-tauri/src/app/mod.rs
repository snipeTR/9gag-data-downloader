//! Tauri uygulama katmanı: pencereler, komutlar, indirme işçisi.

pub mod commands;
pub mod display;
pub mod downloader;
pub mod events;
pub mod state;
pub mod window;

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

use state::AppState;

pub fn run() {
    // Windows arayüz dili Türkçe ise Türkçe, değilse İngilizce.
    crate::i18n::set(crate::i18n::detect());
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let state = AppState::new(state::base_dir())?;
            let webview_dir = state.webview_dir.clone();
            app.manage(state);

            // Ana pencere koddan oluşturulur: WebView2 profili exe yanındaki webview-veri\ klasöründe.
            let main = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title(crate::tr!("9GAG Veri İndirici", "9GAG Data Downloader"))
                .inner_size(920.0, 760.0)
                .min_inner_size(660.0, 540.0)
                .data_directory(webview_dir)
                .additional_browser_args(&window::browser_args())
                .visible(false)
                .build()?;
            // Seçili monitörde (varsayılan: 2. monitör varsa orası) ortalanıp gösterilir.
            display::place(&main);
            main.show()?;
            let handle = app.handle().clone();
            main.on_window_event(move |e| {
                // Gizli 9GAG penceresi açık kalsa da ana pencere kapanınca uygulama kapanır.
                if let WindowEvent::CloseRequested { .. } = e {
                    handle.exit(0);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::initial_state,
            commands::load_export,
            commands::summary,
            commands::anonymize_export,
            commands::start_download,
            commands::control,
            commands::open_login,
            commands::show_ninegag_window,
            commands::reset_browser_profile,
            commands::open_folder,
            commands::quit,
            commands::app_info,
            commands::set_intro_seen,
            commands::monitors,
            commands::set_monitor,
            commands::speed,
            commands::set_speed,
            commands::ninegag_report,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Tauri app");
}
