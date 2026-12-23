//! O painel nativo do macOS, colado no topo da tela.

use std::sync::Arc;

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplicationDidChangeScreenParametersNotification, NSEvent};
use objc2_foundation::{NSNotificationCenter, NSPoint, NSRect, NSSize};
use tauri::{AppHandle, WebviewUrl, Wry};
use tauri_nspanel::{CollectionBehavior, ManagerExt, Panel, PanelBuilder, PanelLevel, StyleMask};

use super::avisos::observar;
use super::tela;
use crate::nativo::NoPalco;
use crate::painel::{Medidas, ALTURA_PALCO, LARGURA_PALCO, ROTULO};
use classe::PainelPilula;

/// Acima da barra de menus (24) e dos ícones de status (25).
const NIVEL: i32 = 27;

/// A macro traz os próprios imports, por isso mora num módulo separado.
mod classe {
    tauri_nspanel::tauri_panel! {
        panel!(PainelPilula {
            config: {
                can_become_key_window: crate::teclado::liberado(),
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}

pub fn criar_painel(app: &AppHandle) -> tauri::Result<()> {
    PanelBuilder::<_, PainelPilula>::new(app, ROTULO)
        .url(WebviewUrl::App("index.html".into()))
        .title("Shark Island")
        .with_window(|janela| {
            janela
                .inner_size(LARGURA_PALCO, ALTURA_PALCO)
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .focused(false)
                .accept_first_mouse(true)
        })
        .no_activate(true)
        .level(PanelLevel::Custom(NIVEL))
        .add_style_mask(StyleMask::empty().nonactivating_panel())
        .collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .stationary()
                .full_screen_auxiliary()
                .ignores_cycle(),
        )
        .has_shadow(false)
        .hides_on_deactivate(false)
        .ignores_mouse_events(true)
        .transparent(true)
        .build()?;
    Ok(())
}

pub fn obter(app: &AppHandle) -> Option<Arc<dyn Panel<Wry>>> {
    app.get_webview_panel(ROTULO).ok()
}

pub fn mostrar_painel(app: &AppHandle) {
    if let Some(painel) = obter(app) {
        painel.order_front_regardless();
    }
}

pub fn aceitar_mouse(app: &AppHandle, aceitar: bool) {
    if let Some(painel) = obter(app) {
        painel.set_ignores_mouse_events(!aceitar);
    }
}

pub fn medidas(_: &AppHandle) -> Option<Medidas> {
    tela::escolher(MainThreadMarker::new()?).map(|tela| tela.medidas)
}

pub fn posicionar(app: &AppHandle) {
    let tela = MainThreadMarker::new().and_then(tela::escolher);
    let (Some(painel), Some(tela)) = (obter(app), tela) else {
        return;
    };
    let quadro = tela.quadro;
    let origem = NSPoint::new(
        quadro.origin.x + (quadro.size.width - LARGURA_PALCO) / 2.0,
        quadro.origin.y + quadro.size.height - ALTURA_PALCO,
    );
    let tamanho = NSSize::new(LARGURA_PALCO, ALTURA_PALCO);
    painel
        .as_panel()
        .setFrame_display(NSRect::new(origem, tamanho), true);
}

pub fn vigiar_telas(app: &AppHandle, ao_mudar: fn(&AppHandle)) {
    let app = app.clone();
    let centro = NSNotificationCenter::defaultCenter();
    let aviso = unsafe { NSApplicationDidChangeScreenParametersNotification };
    observar(&centro, aviso, move || ao_mudar(&app));
}

pub fn mouse_no_palco(app: &AppHandle) -> Option<NoPalco> {
    let palco = obter(app)?.as_panel().frame();
    Some(no_palco(palco, NSEvent::mouseLocation()))
}

/// O macOS mede de baixo para cima.
fn no_palco(palco: NSRect, mouse: NSPoint) -> NoPalco {
    NoPalco {
        do_centro: mouse.x - (palco.origin.x + palco.size.width / 2.0),
        do_topo: palco.origin.y + palco.size.height - mouse.y,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mede_o_mouse_a_partir_do_centro_e_do_topo() {
        let palco = NSRect::new(NSPoint::new(400.0, 500.0), NSSize::new(600.0, 400.0));
        let mouse = no_palco(palco, NSPoint::new(710.0, 890.0));
        assert_eq!((mouse.do_centro, mouse.do_topo), (10.0, 10.0));
    }
}
