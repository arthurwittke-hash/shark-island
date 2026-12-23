//! A janela transparente onde a pílula se move, colada no topo da tela.

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::nativo;

pub const ROTULO: &str = "pilula";
/// Tamanho fixo da janela transparente. A pílula se move dentro dela.
/// Precisa bater com `PALCO` em src/pilula/medidas.ts.
pub const LARGURA_PALCO: f64 = 640.0;
pub const ALTURA_PALCO: f64 = 420.0;
/// Respiro entre a barra do sistema e a pílula flutuante, em telas sem notch.
const RESPIRO_FLUTUANTE: f64 = 6.0;

/// Medidas da tela, em pontos.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Medidas {
    pub tem_notch: bool,
    pub largura_notch: f64,
    pub altura_notch: f64,
    /// Distância entre o topo da tela e o topo da pílula.
    pub margem_topo: f64,
}

impl Medidas {
    /// Sem notch, a pílula flutua logo abaixo da barra que houver no topo.
    pub fn flutuante(altura_da_barra: f64) -> Self {
        Self {
            tem_notch: false,
            largura_notch: 0.0,
            altura_notch: 0.0,
            margem_topo: altura_da_barra.max(0.0) + RESPIRO_FLUTUANTE,
        }
    }
}

pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    nativo::criar_painel(app)?;
    nativo::posicionar(app);
    nativo::mostrar_painel(app);
    nativo::vigiar_telas(app, ajustar);
    Ok(())
}

/// Medidas da tela atual.
#[tauri::command]
pub async fn obter_medidas(app: AppHandle) -> Option<Medidas> {
    let (envia, recebe) = std::sync::mpsc::channel();
    let alvo = app.clone();
    app.run_on_main_thread(move || {
        let _ = envia.send(nativo::medidas(&alvo));
    })
    .ok()?;
    recebe.recv().ok().flatten()
}

/// A tela mudou de tamanho, de escala ou de lugar.
fn ajustar(app: &AppHandle) {
    nativo::posicionar(app);
    if let Some(medidas) = nativo::medidas(app) {
        let _ = app.emit("medidas", medidas);
    }
}
