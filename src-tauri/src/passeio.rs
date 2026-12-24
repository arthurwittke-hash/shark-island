//! O que a janela do cursor (`src/cursor/cursor.ts`) recebe em cada passeio.

use std::time::Duration;

use serde::Serialize;

pub const ROTULO: &str = "cursor";
pub const PAGINA: &str = "cursor.html";
pub const TITULO: &str = "Cursor do Shark Island";
/// Distância abaixo da pílula recolhida onde o cursor nasce e morre.
pub const ABAIXO_DA_PILULA: f64 = 44.0;
/// Onde a demonstração clica, em fração da largura e da altura da tela.
const ALVOS_DA_DEMONSTRACAO: [(f64, f64); 3] = [(0.24, 0.34), (0.74, 0.46), (0.44, 0.74)];

/// Cobre o esmaecer e a viagem mais longa, para a ação só vir depois do cursor.
pub const CHEGADA: Duration = Duration::from_millis(750);

/// Em pontos, a partir do canto de cima à esquerda da janela do cursor.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Ponto {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Serialize)]
pub struct Passeio {
    pub casa: Ponto,
    pub alvos: Vec<Ponto>,
    /// Depois dos alvos, voltar para a pílula e sumir.
    pub fim: bool,
}

impl Passeio {
    pub fn de_demonstracao(casa: Ponto, largura: f64, altura: f64) -> Self {
        let alvos = ALVOS_DA_DEMONSTRACAO.iter().map(|(x, y)| Ponto {
            x: largura * x,
            y: altura * y,
        });
        Self {
            casa,
            alvos: alvos.collect(),
            fim: true,
        }
    }
}
