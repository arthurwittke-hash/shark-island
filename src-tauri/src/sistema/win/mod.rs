//! O computador visto pelo Windows. Por enquanto, só abre apps.

mod apps;
pub mod cofre;

pub use apps::abrir_pagina;

use super::{Alvo, App, Botao, CampoDeTela, Elemento, Instalado, Ponto, Sistema};
use crate::freio::Freio;

const AINDA_NAO: &str = "Nesta versão do Windows, só sei abrir apps.";

/// O modelo só fica sabendo das ferramentas que existem aqui.
pub fn sabe_usar(ferramenta: &str) -> bool {
    ferramenta == "abrir_app"
}

pub struct Windows {
    freio: Freio,
}

impl Windows {
    pub fn novo(freio: Freio, _formulario: String) -> Self {
        Self { freio }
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

    fn novo_documento(&self, _: &App) -> Result<(), String> {
        Err(AINDA_NAO.into())
    }

    fn escrever(&self, _: &App, _: &str) -> Result<(), String> {
        Err(AINDA_NAO.into())
    }

    fn ler_janela(&self, _: &App) -> Result<Vec<Elemento>, String> {
        Err(AINDA_NAO.into())
    }

    fn achar_botao(&self, _: &App, _: &str) -> Result<Box<dyn Botao>, String> {
        Err(AINDA_NAO.into())
    }

    fn achar_campo(&self, _: &App, _: &str) -> Result<Box<dyn CampoDeTela>, String> {
        Err(AINDA_NAO.into())
    }

    fn abrir_formulario(&self) -> Result<App, String> {
        Err(AINDA_NAO.into())
    }

    fn onde(&self, _: Alvo) -> Option<Ponto> {
        None
    }
}

/// O Windows não pede permissão para um app mexer em outro do mesmo usuário.
pub fn tem_permissao() -> bool {
    true
}

pub fn pedir_permissao() {}
