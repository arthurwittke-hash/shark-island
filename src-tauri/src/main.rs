#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod acompanhamento;
mod agente;
mod bandeja;
mod conexao;
mod controle;
#[cfg_attr(windows, path = "cursor_win.rs")]
mod cursor;
mod energia;
mod ensaio;
mod freio;
mod mouse;
mod nativo;
mod painel;
mod servidor;
mod sistema;
#[cfg_attr(windows, path = "teclado_win.rs")]
mod teclado;
mod texto;
mod tradutor;

use log::LevelFilter;
use tauri::{AppHandle, Builder, Manager, RunEvent, Wry};
use tauri_plugin_log::{Target, TargetKind};

fn main() {
    #[cfg(windows)]
    if nativo::ja_esta_aberto() {
        return;
    }

    let comum = Builder::default()
        .plugin(registro())
        .manage(mouse::AreaClicavel::default())
        .manage(energia::Energia::default())
        .manage(controle::Controle::default())
        .manage(acompanhamento::EmCurso::default());
    let app = completar(comum)
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let app = app.handle();
            painel::criar(app)?;
            preparar_controle(app)?;
            bandeja::criar(app)?;
            mouse::vigiar(app);
            energia::vigiar(app);
            // Sem o servidor a pílula ainda abre; só não recebe novidades.
            if let Err(erro) = servidor::iniciar(app) {
                log::error!("servidor local não iniciou: {erro}");
            }
            log::info!("Shark Island pronto");
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("não foi possível iniciar o Shark Island");

    app.run(|app, evento| {
        if let RunEvent::Exit = evento {
            if let Some(conexao) = app.try_state::<servidor::Conexao>() {
                conexao.encerrar();
            }
            log::info!("Shark Island encerrado");
        }
    });
}

/// Junta o que só existe em um dos sistemas.
#[cfg(target_os = "macos")]
fn completar(comum: Builder<Wry>) -> Builder<Wry> {
    comum
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            painel::obter_medidas,
            mouse::definir_area,
            energia::obter_desenho,
            registrar_erro,
            teclado::usar_teclado,
            controle::aviso_aceito,
            controle::aceitar_aviso,
            controle::ver_preparo,
            controle::guardar_chave,
            controle::apagar_chave,
            controle::abrir_pagina_da_chave,
            controle::pedir_permissao,
            controle::controlar_pc,
            acompanhamento::parar_pedido,
            acompanhamento::responder_pergunta,
            cursor::recolher_cursor,
            ensaio::ensaiar_pergunta,
            ensaio::ensaiar_formulario,
        ])
}

#[cfg(windows)]
fn completar(comum: Builder<Wry>) -> Builder<Wry> {
    comum.invoke_handler(tauri::generate_handler![
        painel::obter_medidas,
        mouse::definir_area,
        energia::obter_desenho,
        registrar_erro,
        teclado::usar_teclado,
        controle::aviso_aceito,
        controle::aceitar_aviso,
        controle::ver_preparo,
        controle::guardar_chave,
        controle::apagar_chave,
        controle::abrir_pagina_da_chave,
        controle::pedir_permissao,
        controle::controlar_pc,
        acompanhamento::parar_pedido,
        acompanhamento::responder_pergunta,
        ensaio::ensaiar_pergunta,
        ensaio::ensaiar_formulario,
    ])
}

#[cfg(target_os = "macos")]
fn preparar_controle(app: &AppHandle) -> tauri::Result<()> {
    cursor::criar(app)?;
    // Outro app pode já usar o atalho. O campo continua acessível com o mouse.
    if let Err(erro) = teclado::criar_atalho(app) {
        log::error!("atalho não registrado: {erro}");
    }
    Ok(())
}

#[cfg(windows)]
fn preparar_controle(_: &AppHandle) -> tauri::Result<()> {
    Ok(())
}

/// Com `SHARK_ISLAND_DEPURAR=1`, o log também conta mudanças de tamanho e do mouse.
fn registro<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    let depurar = std::env::var_os("SHARK_ISLAND_DEPURAR").is_some();
    let nosso = if depurar {
        LevelFilter::Debug
    } else {
        LevelFilter::Info
    };
    tauri_plugin_log::Builder::new()
        .level(LevelFilter::Info)
        .level_for(env!("CARGO_CRATE_NAME"), nosso)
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
