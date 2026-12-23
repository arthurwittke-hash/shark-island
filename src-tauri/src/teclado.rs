//! A pílula só recebe o teclado enquanto a pessoa escreve um pedido.

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::nativo::painel;
use crate::painel::ROTULO;

static LIBERADO: AtomicBool = AtomicBool::new(false);

/// O painel consulta isto antes de aceitar virar a janela do teclado.
pub fn liberado() -> bool {
    LIBERADO.load(Ordering::Relaxed)
}

/// Control + Option + S, em qualquer app.
pub fn criar_atalho(app: &AppHandle) -> Result<(), tauri_plugin_global_shortcut::Error> {
    let atalho = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyS);
    app.global_shortcut().on_shortcut(atalho, |app, _, evento| {
        if evento.state() == ShortcutState::Pressed {
            let _ = app.emit("escrever", ());
        }
    })
}

#[tauri::command]
pub fn usar_teclado(app: AppHandle, usar: bool) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || if usar { pegar(&alvo) } else { devolver(&alvo) });
}

fn pegar(app: &AppHandle) {
    let Some(painel) = painel::obter(app) else {
        return;
    };
    LIBERADO.store(true, Ordering::Relaxed);
    painel.order_front_regardless();
    painel.make_key_window();
    if let Some(janela) = app.get_webview_window(ROTULO) {
        let _ = janela.as_ref().set_focus();
    }
    log::debug!("teclado na pílula: {}", painel.as_panel().isKeyWindow());
}

/// Sair e voltar da tela é o que faz o macOS devolver o teclado ao app de antes.
fn devolver(app: &AppHandle) {
    LIBERADO.store(false, Ordering::Relaxed);
    let Some(painel) = painel::obter(app) else {
        return;
    };
    if painel.as_panel().isKeyWindow() {
        painel.hide();
        painel.order_front_regardless();
    }
    log::debug!("teclado na pílula: {}", painel.as_panel().isKeyWindow());
}
