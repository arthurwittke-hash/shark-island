//! O computador visto pelo Windows.

mod apps;
mod botao;
mod campo;
pub mod cofre;
mod elemento;
mod janela;
mod pagina;

pub use apps::abrir_pagina;

use super::{Alvo, App, Botao, CampoDeTela, Elemento, Instalado, Ponto, Sistema};
use crate::freio::Freio;

/// O único navegador onde o formulário de teste abre.
pub const NAVEGADOR: &str = "Microsoft Edge";
/// Como o Menu Iniciar o identifica, com o programa junto: veja `Candidato::instalado`.
pub const ID_DO_NAVEGADOR: &str = "MSEdge msedge";

pub struct Windows {
    freio: Freio,
    /// O endereço do formulário de teste: a única página que o app pode usar.
    formulario: String,
}

impl Windows {
    pub fn novo(freio: Freio, formulario: String) -> Self {
        Self { freio, formulario }
    }
}

impl Sistema for Windows {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String> {
        apps::achar(nome, &self.freio)
    }

    fn abrir_app(&self, app: &Instalado) -> Result<App, String> {
        apps::abrir(app, &self.freio)
    }

    /// Nada é feito em um app que o próprio pedido não abriu.
    fn app_em_uso(&self) -> Option<App> {
        None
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
            Alvo::NovoDocumento(app) | Alvo::Escrever(app) => {
                janela::onde_escrever(app, &self.freio)
            }
            Alvo::Abrir(_) => None,
        }
    }
}

/// O Windows não pede permissão para um app mexer em outro do mesmo usuário.
pub fn tem_permissao() -> bool {
    true
}

pub fn pedir_permissao() {}

#[cfg(test)]
#[path = "testes.rs"]
mod testes;
