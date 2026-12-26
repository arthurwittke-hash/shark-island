//! O computador visto pelo macOS.

mod apps;
mod botao;
mod campo;
pub mod cofre;
mod dock;
mod elemento;
mod janela;
mod pagina;

pub use apps::abrir_pagina;

use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
};
use objc2_core_foundation::{CFBoolean, CFDictionary};

use super::{Alvo, App, Botao, CampoDeTela, Elemento, Instalado, Ponto, Sistema};
use crate::freio::Freio;

const PAGINA_DA_PERMISSAO: &str =
    "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension?Privacy_Accessibility";

/// O único navegador onde o formulário de teste abre.
pub const NAVEGADOR: &str = "Safari";
pub const ID_DO_NAVEGADOR: &str = "com.apple.Safari";

pub struct Mac {
    freio: Freio,
    /// O endereço do formulário de teste: a única página que o app pode usar.
    formulario: String,
}

impl Mac {
    pub fn novo(freio: Freio, formulario: String) -> Self {
        Self { freio, formulario }
    }
}

impl Sistema for Mac {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String> {
        apps::achar(nome)
    }

    fn abrir_app(&self, app: &Instalado) -> Result<App, String> {
        apps::abrir(app, &self.freio)
    }

    fn app_em_uso(&self) -> Option<App> {
        apps::em_uso()
    }

    fn novo_documento(&self, app: &App) -> Result<(), String> {
        janela::novo_documento(app, &self.freio)
    }

    fn escrever(&self, app: &App, texto: &str) -> Result<(), String> {
        janela::escrever(app, texto, &self.freio)
    }

    fn ler_janela(&self, app: &App) -> Result<Vec<Elemento>, String> {
        janela::ler(app, &self.formulario, &self.freio)
    }

    fn achar_botao(&self, app: &App, nome: &str) -> Result<Box<dyn Botao>, String> {
        botao::achar(app, nome, &self.formulario, &self.freio)
    }

    fn achar_campo(&self, app: &App, nome: &str) -> Result<Box<dyn CampoDeTela>, String> {
        campo::achar(app, nome, &self.formulario, &self.freio)
    }

    fn abrir_formulario(&self) -> Result<App, String> {
        pagina::abrir(&self.formulario, &self.freio)
    }

    fn onde(&self, alvo: Alvo) -> Option<Ponto> {
        match alvo {
            Alvo::Abrir(app) => dock::icone(app),
            Alvo::NovoDocumento(app) => janela::onde_criar(app, &self.freio),
            Alvo::Escrever(app) => janela::onde_escrever(app, &self.freio),
        }
    }
}

/// Permissão de Acessibilidade, em Ajustes > Privacidade e Segurança.
pub fn tem_permissao() -> bool {
    unsafe { AXIsProcessTrusted() }
}

/// Põe o app na lista e abre a página dela. Quem concede é a pessoa.
/// Só o aviso do macOS não basta: depois de uma recusa ele deixa de aparecer.
pub fn pedir_permissao() {
    let opcoes = unsafe {
        CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)])
    };
    unsafe { AXIsProcessTrustedWithOptions(Some(opcoes.as_opaque())) };
    abrir_pagina(PAGINA_DA_PERMISSAO);
}
