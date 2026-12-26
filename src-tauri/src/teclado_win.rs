//! A pílula só recebe o teclado enquanto a pessoa escreve um pedido.

use std::sync::atomic::{AtomicIsize, Ordering};

use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow};

use crate::energia;
use crate::nativo::painel;

/// A janela que estava em uso antes da pílula.
static ANTES: AtomicIsize = AtomicIsize::new(0);

/// Control + Alt + S, em qualquer app.
pub fn criar_atalho(app: &AppHandle) -> Result<(), tauri_plugin_global_shortcut::Error> {
    let atalho = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyS);
    app.global_shortcut().on_shortcut(atalho, |app, _, evento| {
        // Pausado, só o ícone perto do relógio traz a pílula de volta.
        if evento.state() != ShortcutState::Pressed || energia::esta_pausado(app) {
            return;
        }
        // O Windows só deixa trocar a janela em uso logo depois do atalho. Quando o campo
        // aparecer, já pode ser tarde.
        pegar(app);
        let _ = app.emit("escrever", ());
    })
}

#[tauri::command]
pub fn usar_teclado(app: AppHandle, usar: bool) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || if usar { pegar(&alvo) } else { devolver(&alvo) });
}

/// Clicar na pílula não a ativa. Por isso ela precisa pedir.
fn pegar(app: &AppHandle) {
    let Some(janela) = painel::obter(app) else {
        return;
    };
    let Ok(pilula) = janela.hwnd() else { return };
    let em_uso = unsafe { GetForegroundWindow() };
    if em_uso != pilula {
        ANTES.store(em_uso.0 as isize, Ordering::Relaxed);
    }
    let deixou = unsafe { SetForegroundWindow(pilula) }.as_bool();
    let _ = janela.as_ref().set_focus();
    log::debug!("teclado na pílula: {deixou}");
}

/// Se a pessoa já foi para outro app, não há o que devolver.
fn devolver(app: &AppHandle) {
    let Some(pilula) = painel::obter(app).and_then(|janela| janela.hwnd().ok()) else {
        return;
    };
    let antes = HWND(ANTES.swap(0, Ordering::Relaxed) as *mut _);
    if unsafe { GetForegroundWindow() } == pilula && !antes.is_invalid() {
        let _ = unsafe { SetForegroundWindow(antes) };
    }
    log::debug!("teclado devolvido");
}
