//! Avisos do macOS: tela bloqueada, tela apagada e mouse em movimento.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2_app_kit::{
    NSEvent, NSEventMask, NSWorkspace, NSWorkspaceScreensDidSleepNotification,
    NSWorkspaceScreensDidWakeNotification,
};
use objc2_foundation::{
    ns_string, NSDistributedNotificationCenter, NSNotification, NSNotificationCenter, NSString,
};
use tauri::AppHandle;

use crate::energia::Tela;

pub fn vigiar_energia(app: &AppHandle, avisar: fn(&AppHandle, Tela)) {
    let distribuido = NSDistributedNotificationCenter::defaultCenter();
    let telas = NSWorkspace::sharedWorkspace().notificationCenter();
    let (dormiu, acordou) = unsafe {
        (
            NSWorkspaceScreensDidSleepNotification,
            NSWorkspaceScreensDidWakeNotification,
        )
    };
    let bloqueou = ns_string!("com.apple.screenIsLocked");
    let desbloqueou = ns_string!("com.apple.screenIsUnlocked");

    let ligar = |centro: &NSNotificationCenter, aviso: &NSString, tela: Tela| {
        let app = app.clone();
        observar(centro, aviso, move || avisar(&app, tela));
    };
    ligar(&distribuido, bloqueou, Tela::Bloqueada(true));
    ligar(&distribuido, desbloqueou, Tela::Bloqueada(false));
    ligar(&telas, dormiu, Tela::Apagada(true));
    ligar(&telas, acordou, Tela::Apagada(false));
}

/// Só avisa enquanto o mouse está sobre os outros apps.
pub fn vigiar_mouse(app: &AppHandle, ao_mover: fn(&AppHandle)) {
    let app = app.clone();
    let bloco = RcBlock::new(move |_: NonNull<NSEvent>| ao_mover(&app));
    let mascara = NSEventMask::MouseMoved | NSEventMask::LeftMouseDragged;
    let monitor = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mascara, &bloco);
    // O monitor vale enquanto o app viver.
    std::mem::forget(monitor);
}

/// Observa um aviso do macOS durante toda a vida do app.
pub fn observar(centro: &NSNotificationCenter, aviso: &NSString, acao: impl Fn() + 'static) {
    let bloco = RcBlock::new(move |_: NonNull<NSNotification>| acao());
    let observador = unsafe {
        centro.addObserverForName_object_queue_usingBlock(Some(aviso), None, None, &bloco)
    };
    std::mem::forget(observador);
}
