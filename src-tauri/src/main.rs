#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bandeja;
mod energia;
mod mouse;
mod painel;
mod tela;

use tauri::{ActivationPolicy, RunEvent};
use tauri_plugin_log::{Target, TargetKind};

fn main() {
    let app = tauri::Builder::default()
        .plugin(registro())
        .plugin(tauri_nspanel::init())
        .manage(mouse::AreaClicavel::default())
        .manage(energia::Energia::default())
        .invoke_handler(tauri::generate_handler![
            painel::obter_medidas,
            mouse::definir_area,
            energia::obter_desenho,
            registrar_erro,
        ])
        .setup(|app| {
            app.set_activation_policy(ActivationPolicy::Accessory);
            let app = app.handle();
            painel::criar(app)?;
            bandeja::criar(app)?;
            mouse::vigiar(app);
            energia::vigiar(app);
            log::info!("Shark Island pronto");
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("não foi possível iniciar o Shark Island");

    app.run(|app, evento| {
        if let RunEvent::Exit = evento {
            log::info!("Shark Island encerrado");
            app.cleanup_before_exit();
        }
    });
}

fn registro<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .clear_targets()
        .target(Target::new(TargetKind::Stderr))
        .target(Target::new(TargetKind::LogDir { file_name: None }))
        .build()
}

/// Recebe falhas da interface. O texto vem do nosso código, nunca dos hooks.
#[tauri::command]
fn registrar_erro(mensagem: String) {
    const LIMITE: usize = 300;
    let curta: String = mensagem.chars().take(LIMITE).collect();
    log::error!("interface: {curta}");
}
