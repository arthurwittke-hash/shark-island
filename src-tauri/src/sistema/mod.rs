//! O que o agente precisa do computador. Cada sistema operacional tem a sua pasta,
//! com uma implementação de `Sistema` e de `cofre`.

use crate::freio::Freio;

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::{
    abrir_pagina, cofre, pedir_permissao, tem_permissao, Mac as Atual, ID_DO_NAVEGADOR, NAVEGADOR,
};

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::{
    abrir_pagina, cofre, pedir_permissao, tem_permissao, Windows as Atual, ID_DO_NAVEGADOR,
    NAVEGADOR,
};

/// Um app instalado, ainda não aberto.
#[derive(Clone, Debug, PartialEq)]
pub struct Instalado {
    pub nome: String,
    pub identificador: String,
    pub caminho: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    pub nome: String,
    pub identificador: String,
    pub processo: i32,
}

/// Ponto na tela, em pontos, a partir do canto de cima à esquerda da tela principal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ponto {
    pub x: f64,
    pub y: f64,
}

/// Onde uma ação vai acontecer. O clique sabe o próprio lugar: veja `Botao`.
#[derive(Clone, Copy)]
pub enum Alvo<'a> {
    #[cfg_attr(
        windows,
        allow(
            dead_code,
            reason = "o Windows não conta onde fica o ícone de cada app"
        )
    )]
    Abrir(&'a Instalado),
    NovoDocumento(&'a App),
    Escrever(&'a App),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Papel {
    Titulo,
    Texto,
    Campo,
    Botao,
    Link,
    Opcao,
    Menu,
}

/// Algo visível na janela. Campos de senha nunca chegam a virar um `Elemento`.
#[derive(Clone, Debug, PartialEq)]
pub struct Elemento {
    pub papel: Papel,
    pub nome: String,
    pub valor: String,
}

/// Algo que dá para clicar, já encontrado na tela.
pub trait Botao {
    fn papel(&self) -> Papel;
    /// O nome lido na tela, não o que o modelo pediu.
    fn nome(&self) -> &str;
    fn janela(&self) -> &str;
    fn onde(&self) -> Option<Ponto>;
    /// Recusa se o botão mudou de nome depois de encontrado.
    fn clicar(&self) -> Result<(), String>;
}

/// Um campo de texto já encontrado na tela.
pub trait CampoDeTela {
    fn onde(&self) -> Option<Ponto>;
    /// Só preenche campo vazio. Não aperta Enter.
    fn preencher(&self, valor: &str, freio: &Freio) -> Result<(), String>;
}

/// O `Err` é uma frase curta que explica ao modelo o que não deu certo.
pub trait Sistema {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String>;
    fn abrir_app(&self, app: &Instalado) -> Result<App, String>;
    fn app_em_uso(&self) -> Option<App>;
    fn novo_documento(&self, app: &App) -> Result<(), String>;
    /// Não apaga nada e não aperta teclas. O Mac insere no ponto do cursor; o Windows só
    /// aceita um campo vazio.
    fn escrever(&self, app: &App, texto: &str) -> Result<(), String>;
    fn ler_janela(&self, app: &App) -> Result<Vec<Elemento>, String>;
    /// Só aceita um nome exato que apareça uma única vez na janela.
    fn achar_botao(&self, app: &App, nome: &str) -> Result<Box<dyn Botao>, String>;
    fn achar_campo(&self, app: &App, nome: &str) -> Result<Box<dyn CampoDeTela>, String>;
    /// A única página da internet que o app usa, feita por ele, no navegador que vem com o sistema.
    fn abrir_formulario(&self) -> Result<App, String>;
    /// `None` quando não dá para saber: nunca é um palpite.
    fn onde(&self, alvo: Alvo) -> Option<Ponto>;
}
