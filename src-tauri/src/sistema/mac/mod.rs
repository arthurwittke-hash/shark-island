//! O computador visto pelo macOS.

mod apps;
pub mod cofre;
mod elemento;
mod janela;

pub use apps::abrir_pagina;

use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
};
use objc2_core_foundation::{CFBoolean, CFDictionary};

use super::{App, Elemento, Instalado, Sistema};

pub struct Mac;

impl Sistema for Mac {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String> {
        apps::achar(nome)
    }

    fn abrir_app(&self, app: &Instalado) -> Result<App, String> {
        apps::abrir(app)
    }

    fn app_em_uso(&self) -> Option<App> {
        apps::em_uso()
    }

    fn novo_documento(&self, app: &App) -> Result<(), String> {
        janela::novo_documento(app)
    }

    fn escrever(&self, app: &App, texto: &str) -> Result<(), String> {
        janela::escrever(app, texto)
    }

    fn ler_janela(&self, app: &App) -> Result<Vec<Elemento>, String> {
        janela::ler(app)
    }
}

/// Permissão de Acessibilidade, em Ajustes > Privacidade e Segurança.
pub fn tem_permissao() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Mostra o pedido do próprio macOS. Quem concede é a pessoa, nos Ajustes.
pub fn pedir_permissao() {
    let opcoes = unsafe {
        CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)])
    };
    unsafe { AXIsProcessTrustedWithOptions(Some(opcoes.as_opaque())) };
}
