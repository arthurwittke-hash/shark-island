//! Mede a tela e o notch pelas APIs do macOS.

use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use objc2_foundation::NSRect;
use serde::Serialize;

/// Respiro entre a barra de menus e a pílula flutuante, em telas sem notch.
const RESPIRO_FLUTUANTE: f64 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Medidas {
    pub tem_notch: bool,
    pub largura_notch: f64,
    pub altura_notch: f64,
    /// Distância entre o topo da tela e o topo da pílula.
    pub margem_topo: f64,
}

/// O que o macOS informa sobre uma tela, em pontos.
struct Leitura {
    largura: f64,
    area_esquerda: f64,
    area_direita: f64,
    recuo_topo: f64,
    altura_barra: f64,
}

pub struct Tela {
    pub quadro: NSRect,
    pub medidas: Medidas,
}

/// Prefere a tela com notch. Sem ela, usa a principal.
pub fn escolher(mtm: MainThreadMarker) -> Option<Tela> {
    let telas = NSScreen::screens(mtm);
    let com_notch = telas.iter().find(|tela| tela.safeAreaInsets().top > 0.0);
    let tela = com_notch.or_else(|| telas.firstObject())?;
    Some(Tela {
        quadro: tela.frame(),
        medidas: calcular(&ler(&tela)),
    })
}

fn ler(tela: &Retained<NSScreen>) -> Leitura {
    let quadro = tela.frame();
    let visivel = tela.visibleFrame();
    let topo = quadro.origin.y + quadro.size.height;
    Leitura {
        largura: quadro.size.width,
        area_esquerda: tela.auxiliaryTopLeftArea().size.width,
        area_direita: tela.auxiliaryTopRightArea().size.width,
        recuo_topo: tela.safeAreaInsets().top,
        altura_barra: topo - (visivel.origin.y + visivel.size.height),
    }
}

fn calcular(leitura: &Leitura) -> Medidas {
    let largura_notch = leitura.largura - leitura.area_esquerda - leitura.area_direita;
    let tem_notch = leitura.recuo_topo > 0.0 && leitura.area_esquerda > 0.0 && largura_notch > 0.0;
    if tem_notch {
        return Medidas {
            tem_notch,
            largura_notch,
            altura_notch: leitura.recuo_topo,
            margem_topo: 0.0,
        };
    }
    Medidas {
        tem_notch,
        largura_notch: 0.0,
        altura_notch: 0.0,
        margem_topo: leitura.altura_barra.max(0.0) + RESPIRO_FLUTUANTE,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mede_o_notch_pelo_que_sobra_entre_as_areas_laterais() {
        let medidas = calcular(&Leitura {
            largura: 1512.0,
            area_esquerda: 663.5,
            area_direita: 663.5,
            recuo_topo: 32.0,
            altura_barra: 33.0,
        });
        assert!(medidas.tem_notch);
        assert_eq!(medidas.largura_notch, 185.0);
        assert_eq!(medidas.altura_notch, 32.0);
        assert_eq!(medidas.margem_topo, 0.0);
    }

    #[test]
    fn sem_notch_flutua_abaixo_da_barra_de_menus() {
        let medidas = calcular(&Leitura {
            largura: 1920.0,
            area_esquerda: 0.0,
            area_direita: 0.0,
            recuo_topo: 0.0,
            altura_barra: 24.0,
        });
        assert!(!medidas.tem_notch);
        assert_eq!(medidas.margem_topo, 24.0 + RESPIRO_FLUTUANTE);
    }
}
