//! Diz à interface quando vale a pena desenhar.

use std::ptr::NonNull;
use std::sync::Mutex;

use block2::RcBlock;
use objc2_app_kit::{
    NSWorkspace, NSWorkspaceScreensDidSleepNotification, NSWorkspaceScreensDidWakeNotification,
};
use objc2_foundation::{
    ns_string, NSDistributedNotificationCenter, NSNotification, NSNotificationCenter, NSString,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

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
    let distribuido = NSDistributedNotificationCenter::defaultCenter();
    let telas = NSWorkspace::sharedWorkspace().notificationCenter();
    let (dormiu, acordou) = unsafe {
        (
            NSWorkspaceScreensDidSleepNotification,
            NSWorkspaceScreensDidWakeNotification,
        )
    };

    let ligar = |centro: &NSNotificationCenter, aviso: &NSString, ajuste: fn(&mut Motivos)| {
        let app = app.clone();
        observar(centro, aviso, move || mudar(&app, ajuste));
    };
    ligar(&distribuido, ns_string!("com.apple.screenIsLocked"), |m| {
        m.bloqueada = true
    });
    ligar(
        &distribuido,
        ns_string!("com.apple.screenIsUnlocked"),
        |m| m.bloqueada = false,
    );
    ligar(&telas, dormiu, |m| m.apagada = true);
    ligar(&telas, acordou, |m| m.apagada = false);
}

/// Observa um aviso do macOS durante toda a vida do app.
pub fn observar(centro: &NSNotificationCenter, aviso: &NSString, acao: impl Fn() + 'static) {
    let bloco = RcBlock::new(move |_: NonNull<NSNotification>| acao());
    let observador = unsafe {
        centro.addObserverForName_object_queue_usingBlock(Some(aviso), None, None, &bloco)
    };
    std::mem::forget(observador);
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
