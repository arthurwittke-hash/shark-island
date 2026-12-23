//! O cursor do tubarão: um desenho numa janela transparente sobre a tela toda.
//! O mouse de verdade não se mexe, e os cliques atravessam a janela.

use std::time::Duration;

use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_foundation::NSRect;
use serde::Serialize;
use tauri::{AppHandle, Emitter, WebviewUrl};
use tauri_nspanel::{CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

use crate::freio::Freio;
use crate::nativo::tela;
use crate::sistema;
use classe::PainelCursor;

const ROTULO: &str = "cursor";
/// Acima dos menus abertos (101), onde o app vai clicar.
const NIVEL: i32 = 102;
/// Distância abaixo da pílula recolhida onde o cursor nasce e morre.
const ABAIXO_DA_PILULA: f64 = 44.0;
/// Onde a demonstração clica, em fração da largura e da altura da tela.
const ALVOS_DA_DEMONSTRACAO: [(f64, f64); 3] = [(0.24, 0.34), (0.74, 0.46), (0.44, 0.74)];

/// Cobre o esmaecer e a viagem mais longa, para a ação só vir depois do cursor.
const CHEGADA: Duration = Duration::from_millis(750);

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
    /// Depois dos alvos, voltar para a pílula e sumir.
    fim: bool,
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
    na_thread_principal(app, |app, mtm| {
        let Some(tela) = tela::escolher(mtm) else {
            return;
        };
        let tamanho = tela.quadro.size;
        let alvos = ALVOS_DA_DEMONSTRACAO.iter().map(|(x, y)| Ponto {
            x: tamanho.width * x,
            y: tamanho.height * y,
        });
        let passeio = Passeio {
            casa: casa(&tela),
            alvos: alvos.collect(),
            fim: true,
        };
        passear(app, tela.quadro, passeio);
    });
}

/// Leva o cursor até o alvo e espera. Sem posição, ele fica perto da pílula.
pub fn apontar(app: &AppHandle, alvo: Option<sistema::Ponto>, freio: &Freio) {
    log::debug!(
        "cursor: posição {}",
        if alvo.is_some() {
            "conhecida"
        } else {
            "desconhecida"
        }
    );
    mover(app, alvo, false);
    freio.dormir(CHEGADA);
}

/// Fim do pedido: volta para a pílula e desaparece.
pub fn encerrar(app: &AppHandle) {
    mover(app, None, true);
}

fn mover(app: &AppHandle, alvo: Option<sistema::Ponto>, fim: bool) {
    na_thread_principal(app, move |app, mtm| {
        let Some(tela) = tela::escolher(mtm) else {
            return;
        };
        // A janela vai para a tela onde está o alvo.
        let no_alvo = alvo.and_then(|ponto| localizar(mtm, ponto));
        let (quadro, alvos) = match no_alvo {
            Some((quadro, ponto)) => (quadro, vec![ponto]),
            None => (tela.quadro, Vec::new()),
        };
        let passeio = Passeio {
            casa: casa(&tela),
            alvos,
            fim,
        };
        passear(app, quadro, passeio);
    });
}

fn na_thread_principal(
    app: &AppHandle,
    tarefa: impl FnOnce(&AppHandle, MainThreadMarker) + Send + 'static,
) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(mtm) = MainThreadMarker::new() {
            tarefa(&alvo, mtm);
        }
    });
}

fn casa(tela: &tela::Tela) -> Ponto {
    let medidas = tela.medidas;
    Ponto {
        x: tela.quadro.size.width / 2.0,
        y: medidas.margem_topo + medidas.altura_notch.max(32.0) + ABAIXO_DA_PILULA,
    }
}

/// A tela que contém o ponto e a posição dele dentro dela. `None` se estiver fora de todas.
fn localizar(mtm: MainThreadMarker, ponto: sistema::Ponto) -> Option<(NSRect, Ponto)> {
    let telas = NSScreen::screens(mtm);
    let altura_principal = telas.firstObject()?.frame().size.height;
    telas.iter().find_map(|tela| {
        let quadro = tela.frame();
        dentro(quadro, altura_principal, ponto).map(|local| (quadro, local))
    })
}

/// O macOS mede as telas de baixo para cima; a Acessibilidade, de cima para baixo.
fn dentro(quadro: NSRect, altura_principal: f64, ponto: sistema::Ponto) -> Option<Ponto> {
    let x = ponto.x - quadro.origin.x;
    let y = ponto.y - (altura_principal - quadro.origin.y - quadro.size.height);
    let cabe = (0.0..=quadro.size.width).contains(&x) && (0.0..=quadro.size.height).contains(&y);
    cabe.then_some(Ponto { x, y })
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

#[cfg(test)]
mod testes {
    use super::*;
    use objc2_foundation::{NSPoint, NSSize};

    fn na_tela(x: f64, y: f64, quadro: [f64; 4]) -> Option<(f64, f64)> {
        let [ox, oy, largura, altura] = quadro;
        let quadro = NSRect::new(NSPoint::new(ox, oy), NSSize::new(largura, altura));
        dentro(quadro, 1000.0, sistema::Ponto { x, y }).map(|p| (p.x, p.y))
    }

    #[test]
    fn converte_para_a_tela_certa() {
        let principal = [0.0, 0.0, 1500.0, 1000.0];
        // Um monitor à direita, com o topo 200 pontos acima do principal.
        let externo = [1500.0, 120.0, 1920.0, 1080.0];
        assert_eq!(na_tela(10.0, 20.0, principal), Some((10.0, 20.0)));
        assert_eq!(na_tela(1600.0, -150.0, externo), Some((100.0, 50.0)));
        assert_eq!(na_tela(1600.0, -150.0, principal), None);
        assert_eq!(na_tela(700.0, 1040.0, principal), None);
    }
}
