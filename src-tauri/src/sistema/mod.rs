//! O que o agente precisa do computador. Cada sistema operacional tem a sua pasta:
//! para o Windows, basta outra implementação de `Sistema` e de `cofre`.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::{abrir_pagina, cofre, pedir_permissao, tem_permissao, Mac as Atual};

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

/// O `Err` é uma frase curta que explica ao modelo o que não deu certo.
pub trait Sistema {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String>;
    fn abrir_app(&self, app: &Instalado) -> Result<App, String>;
    fn app_em_uso(&self) -> Option<App>;
    fn novo_documento(&self, app: &App) -> Result<(), String>;
    /// Insere no ponto do cursor, sem apagar nada e sem apertar teclas.
    fn escrever(&self, app: &App, texto: &str) -> Result<(), String>;
    fn ler_janela(&self, app: &App) -> Result<Vec<Elemento>, String>;
}
