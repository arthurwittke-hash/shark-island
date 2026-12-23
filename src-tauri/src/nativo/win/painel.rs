//! A janela da pílula: transparente, sempre na frente e sem nunca pegar o teclado.

use tauri::{
    AppHandle, LogicalSize, Manager, Monitor, PhysicalPosition, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows::Win32::Foundation::POINT;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
};

use crate::nativo::NoPalco;
use crate::painel::{Medidas, ALTURA_PALCO, LARGURA_PALCO, ROTULO};

pub fn criar_painel(app: &AppHandle) -> tauri::Result<()> {
    let janela = WebviewWindowBuilder::new(app, ROTULO, WebviewUrl::App("index.html".into()))
        .title("Shark Island")
        .inner_size(LARGURA_PALCO, ALTURA_PALCO)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focused(false)
        .focusable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;
    janela.set_ignore_cursor_events(true)
}

pub fn obter(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(ROTULO)
}

/// Outra janela "sempre na frente" pode ter passado por cima: volta para o topo da pilha.
pub fn mostrar_painel(app: &AppHandle) {
    let Some(janela) = obter(app) else { return };
    let _ = janela.show();
    if let Ok(hwnd) = janela.hwnd() {
        let so_a_ordem = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
        let _ = unsafe { SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, so_a_ordem) };
    }
}

pub fn aceitar_mouse(app: &AppHandle, aceitar: bool) {
    if let Some(janela) = obter(app) {
        let _ = janela.set_ignore_cursor_events(!aceitar);
    }
}

pub fn medidas(app: &AppHandle) -> Option<Medidas> {
    let tela = principal(app)?;
    let barra = tela.work_area().position.y - tela.position().y;
    Some(Medidas::flutuante(f64::from(barra) / tela.scale_factor()))
}

/// Primeiro o lugar, depois o tamanho: cada tela pode ter a sua escala.
pub fn posicionar(app: &AppHandle) {
    let (Some(janela), Some(tela)) = (obter(app), principal(app)) else {
        return;
    };
    let largura = LARGURA_PALCO * tela.scale_factor();
    let sobra = (f64::from(tela.size().width) - largura) / 2.0;
    let origem = PhysicalPosition::new(tela.position().x + sobra.round() as i32, tela.position().y);
    let _ = janela.set_position(origem);
    let _ = janela.set_size(LogicalSize::new(LARGURA_PALCO, ALTURA_PALCO));
}

fn principal(app: &AppHandle) -> Option<Monitor> {
    app.primary_monitor().ok().flatten()
}

/// `None` com a tela bloqueada, quando o Windows não conta onde o mouse está.
pub fn mouse() -> Option<(i32, i32)> {
    let mut ponto = POINT::default();
    unsafe { GetCursorPos(&mut ponto) }.ok()?;
    Some((ponto.x, ponto.y))
}

pub fn mouse_no_palco(app: &AppHandle) -> Option<NoPalco> {
    let janela = obter(app)?;
    let (x, y) = mouse()?;
    let (origem, tamanho) = (janela.outer_position().ok()?, janela.outer_size().ok()?);
    let escala = janela.scale_factor().ok()?;
    let centro = f64::from(origem.x) + f64::from(tamanho.width) / 2.0;
    Some(NoPalco {
        do_centro: (f64::from(x) - centro) / escala,
        do_topo: f64::from(y - origem.y) / escala,
    })
}
