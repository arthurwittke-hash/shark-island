//! O cursor do tubarão: um desenho numa janela transparente sobre a tela toda.
//! O mouse de verdade não se mexe, e os cliques atravessam a janela.

use objc2::MainThreadMarker;
use objc2_foundation::NSRect;
use serde::Serialize;
use tauri::{AppHandle, Emitter, WebviewUrl};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

use crate::tela;
use classe::PainelCursor;

const ROTULO: &str = "cursor";
/// Acima dos menus abertos (101), onde o app vai clicar.
const NIVEL: i32 = 102;
/// Distância abaixo da pílula recolhida onde o cursor nasce e morre.
const ABAIXO_DA_PILULA: f64 = 44.0;
/// Onde a demonstração clica, em fração da largura e da altura da tela.
const ALVOS_DA_DEMONSTRACAO: [(f64, f64); 3] = [(0.24, 0.34), (0.74, 0.46), (0.44, 0.74)];

/// A macro traz os próprios imports, por isso mora num módulo separado.
mod classe {
    tauri_nspanel::tauri_panel! {
        panel!(PainelCursor {
            config: {
                can_become_key_window: false,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}

#[derive(Clone, Copy, Serialize)]
struct Ponto {
    x: f64,
    y: f64,
}

#[derive(Clone, Serialize)]
struct Passeio {
    casa: Ponto,
    alvos: Vec<Ponto>,
}

/// A janela nasce escondida e só aparece durante um passeio.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    PanelBuilder::<_, PainelCursor>::new(app, ROTULO)
        .url(WebviewUrl::App("cursor.html".into()))
        .title("Cursor do Shark Island")
        .with_window(|janela| {
            janela
                .decorations(false)
                .transparent(true)
                .shadow(false)
                .resizable(false)
                .focused(false)
                .visible(false)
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

/// Passeia por três pontos da tela, sem tocar em nada.
pub fn demonstrar(app: &AppHandle) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tela) = MainThreadMarker::new().and_then(tela::escolher) else {
            return;
        };
        let medidas = tela.medidas;
        let tamanho = tela.quadro.size;
        let casa = Ponto {
            x: tamanho.width / 2.0,
            y: medidas.margem_topo + medidas.altura_notch.max(32.0) + ABAIXO_DA_PILULA,
        };
        let alvos = ALVOS_DA_DEMONSTRACAO
            .iter()
            .map(|(x, y)| Ponto {
                x: tamanho.width * x,
                y: tamanho.height * y,
            })
            .collect();
        passear(&alvo, tela.quadro, Passeio { casa, alvos });
    });
}

/// Precisa rodar na thread principal.
fn passear(app: &AppHandle, quadro: NSRect, passeio: Passeio) {
    let Ok(painel) = app.get_webview_panel(ROTULO) else {
        return;
    };
    painel.as_panel().setFrame_display(quadro, true);
    painel.order_front_regardless();
    log::info!("cursor em passeio");
    let _ = app.emit_to(ROTULO, "passeio", passeio);
}

#[tauri::command]
pub fn recolher_cursor(app: AppHandle) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Ok(painel) = alvo.get_webview_panel(ROTULO) {
            painel.hide();
            log::info!("cursor recolhido");
        }
    });
}
