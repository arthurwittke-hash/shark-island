//! Diz à interface quando vale a pena desenhar.

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::nativo;

/// O que o sistema conta sobre a tela.
#[derive(Clone, Copy, Debug)]
pub enum Tela {
    Bloqueada(bool),
    Apagada(bool),
}

#[derive(Clone, Copy, Debug, Default)]
struct Motivos {
    pausado: bool,
    bloqueada: bool,
    apagada: bool,
}

#[derive(Default)]
pub struct Energia(Mutex<Motivos>);

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Desenho {
    ativo: bool,
    pausado: bool,
}

impl From<Motivos> for Desenho {
    fn from(motivos: Motivos) -> Self {
        Self {
            ativo: !(motivos.pausado || motivos.bloqueada || motivos.apagada),
            pausado: motivos.pausado,
        }
    }
}

#[tauri::command]
pub fn obter_desenho(energia: State<Energia>) -> Desenho {
    energia
        .0
        .lock()
        .map(|motivos| *motivos)
        .unwrap_or_default()
        .into()
}

pub fn pausar(app: &AppHandle, pausado: bool) {
    mudar(app, |motivos| motivos.pausado = pausado);
}

pub fn esta_pausado(app: &AppHandle) -> bool {
    app.state::<Energia>()
        .0
        .lock()
        .is_ok_and(|motivos| motivos.pausado)
}

fn mudar(app: &AppHandle, ajuste: impl FnOnce(&mut Motivos)) {
    let energia = app.state::<Energia>();
    let Ok(mut motivos) = energia.0.lock() else {
        return;
    };
    ajuste(&mut motivos);
    let desenho = Desenho::from(*motivos);
    drop(motivos);
    let _ = app.emit("desenho", desenho);
}

pub fn vigiar(app: &AppHandle) {
    nativo::vigiar_energia(app, |app, tela| {
        mudar(app, |motivos| match tela {
            Tela::Bloqueada(sim) => motivos.bloqueada = sim,
            Tela::Apagada(sim) => motivos.apagada = sim,
        });
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn desenha_so_com_a_tela_acesa_desbloqueada_e_sem_pausa() {
        assert!(Desenho::from(Motivos::default()).ativo);
        for motivos in [
            Motivos {
                pausado: true,
                ..Default::default()
            },
            Motivos {
                bloqueada: true,
                ..Default::default()
            },
            Motivos {
                apagada: true,
                ..Default::default()
            },
        ] {
            assert!(!Desenho::from(motivos).ativo);
        }
    }
}
