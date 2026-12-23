//! Cria o painel nativo e o mantém colado no topo da tela.

use std::sync::Arc;

use objc2::MainThreadMarker;
use objc2_app_kit::NSApplicationDidChangeScreenParametersNotification;
use objc2_foundation::{NSNotificationCenter, NSPoint, NSRect, NSSize};
use tauri::{AppHandle, Emitter, WebviewUrl, Wry};
use tauri_nspanel::{CollectionBehavior, ManagerExt, Panel, PanelBuilder, PanelLevel, StyleMask};

use crate::energia::observar;
use crate::tela::{self, Medidas};
use classe::PainelPilula;

pub const ROTULO: &str = "pilula";
/// Acima da barra de menus (24) e dos ícones de status (25).
const NIVEL: i32 = 27;
/// Tamanho fixo da janela transparente. A pílula se move dentro dela.
/// Precisa bater com `PALCO` em src/pilula/medidas.ts.
const LARGURA_PALCO: f64 = 640.0;
const ALTURA_PALCO: f64 = 420.0;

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

pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let painel = PanelBuilder::<_, PainelPilula>::new(app, ROTULO)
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

    posicionar(painel.as_ref());
    painel.order_front_regardless();
    acompanhar_telas(app);
    Ok(())
}

pub fn obter(app: &AppHandle) -> Option<Arc<dyn Panel<Wry>>> {
    app.get_webview_panel(ROTULO).ok()
}

/// Medidas da tela atual, em pontos.
#[tauri::command]
pub async fn obter_medidas(app: AppHandle) -> Option<Medidas> {
    let (envia, recebe) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = envia.send(medidas_atuais());
    })
    .ok()?;
    recebe.recv().ok().flatten()
}

fn medidas_atuais() -> Option<Medidas> {
    tela::escolher(MainThreadMarker::new()?).map(|tela| tela.medidas)
}

fn posicionar(painel: &dyn Panel<Wry>) {
    let Some(tela) = MainThreadMarker::new().and_then(tela::escolher) else {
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

fn acompanhar_telas(app: &AppHandle) {
    let app = app.clone();
    let centro = NSNotificationCenter::defaultCenter();
    let aviso = unsafe { NSApplicationDidChangeScreenParametersNotification };
    observar(&centro, aviso, move || {
        if let Some(painel) = obter(&app) {
            posicionar(painel.as_ref());
        }
        if let Some(medidas) = medidas_atuais() {
            let _ = app.emit("medidas", medidas);
        }
    });
}
