//! Fora da pílula, o clique passa para o app de baixo.
//!
//! A janela é maior que a pílula, então ela ignora o mouse por padrão e só
//! passa a aceitá-lo enquanto o cursor está sobre a parte preta.

use std::sync::Mutex;
use std::time::Duration;

use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::nativo::{self, NoPalco};

/// Com o cursor dentro, o monitor global se cala; conferimos a saída assim.
const INTERVALO_DENTRO: Duration = Duration::from_millis(50);

/// Área preta, centrada no palco e medida a partir do topo.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct Area {
    largura: f64,
    altura: f64,
    topo: f64,
}

#[derive(Default)]
struct Situacao {
    area: Area,
    dentro: bool,
}

#[derive(Default)]
pub struct AreaClicavel(Mutex<Situacao>);

impl Area {
    fn contem(&self, mouse: NoPalco) -> bool {
        let NoPalco { do_centro, do_topo } = mouse;
        // O cursor encostado na borda da tela pode marcar uma fração acima do topo.
        let encostado = self.topo == 0.0 && do_topo <= 0.0;
        let na_vertical = do_topo >= self.topo && do_topo <= self.topo + self.altura;
        do_centro.abs() <= self.largura / 2.0 && (na_vertical || encostado)
    }
}

/// A interface avisa sempre que a pílula muda de tamanho.
#[tauri::command]
pub fn definir_area(app: AppHandle, area: Area) {
    log::debug!("{area:?}");
    if let Ok(mut situacao) = app.state::<AreaClicavel>().0.lock() {
        situacao.area = area;
    }
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || conferir(&alvo));
}

pub fn vigiar(app: &AppHandle) {
    nativo::vigiar_mouse(app, conferir);
}

/// Precisa rodar na thread principal.
fn conferir(app: &AppHandle) {
    let Some(mouse) = nativo::mouse_no_palco(app) else {
        return;
    };
    let estado = app.state::<AreaClicavel>();
    let Ok(mut situacao) = estado.0.lock() else {
        return;
    };
    let dentro = situacao.area.contem(mouse);
    if dentro == situacao.dentro {
        return;
    }
    situacao.dentro = dentro;
    drop(situacao);

    log::debug!("mouse dentro: {dentro}");
    nativo::aceitar_mouse(app, dentro);
    let _ = app.emit("mouse", dentro);
    if dentro {
        acompanhar_saida(app.clone());
    }
}

fn acompanhar_saida(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(INTERVALO_DENTRO);
        let ainda_dentro = app
            .state::<AreaClicavel>()
            .0
            .lock()
            .is_ok_and(|situacao| situacao.dentro);
        if !ainda_dentro {
            return;
        }
        let alvo = app.clone();
        if app.run_on_main_thread(move || conferir(&alvo)).is_err() {
            return;
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    const AREA: Area = Area {
        largura: 200.0,
        altura: 40.0,
        topo: 0.0,
    };

    fn mouse(do_centro: f64, do_topo: f64) -> NoPalco {
        NoPalco { do_centro, do_topo }
    }

    #[test]
    fn aceita_o_cursor_sobre_a_pilula() {
        assert!(AREA.contem(mouse(0.0, 10.0)));
        assert!(AREA.contem(mouse(0.0, -0.5)));
    }

    #[test]
    fn deixa_passar_fora_da_pilula() {
        assert!(!AREA.contem(mouse(110.0, 10.0)));
        assert!(!AREA.contem(mouse(0.0, 50.0)));
    }

    #[test]
    fn respeita_a_margem_da_pilula_flutuante() {
        let flutuante = Area { topo: 30.0, ..AREA };
        assert!(!flutuante.contem(mouse(0.0, 10.0)));
        assert!(flutuante.contem(mouse(0.0, 40.0)));
    }
}
