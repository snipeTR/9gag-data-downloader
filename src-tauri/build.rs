const COMMANDS: &[&str] = &[
    "initial_state",
    "load_export",
    "summary",
    "anonymize_export",
    "start_download",
    "control",
    "open_login",
    "show_ninegag_window",
    "reset_browser_profile",
    "open_folder",
    "quit",
    "app_info",
    "set_intro_seen",
    "monitors",
    "set_monitor",
    "speed",
    "set_speed",
    "ninegag_report",
];

fn main() {
    // Komutlar için izinler üretilir; hangi pencerenin hangi komutu çağırabileceği
    // capabilities/*.json dosyalarında tanımlanır.
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("tauri-build başarısız");
}
