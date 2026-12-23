//! O que o agente conta para a pessoa, e o que pergunta a ela.

use serde::Serialize;

use super::motor::Falha;
use crate::sistema::{Botao, Ponto};

/// Um passo em andamento, do jeito que aparece na pílula.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Andamento {
    pub frase: String,
    pub detalhe: String,
    /// Um dos nomes de `Icone`, em tipos.ts.
    pub icone: &'static str,
}

/// Tudo aqui vem da tela, nunca do que o modelo escreveu.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pergunta {
    pub botao: String,
    pub app: String,
    pub janela: String,
}

impl Pergunta {
    pub fn sobre(botao: &dyn Botao, app: &str) -> Self {
        Self {
            botao: botao.nome().to_owned(),
            app: app.to_owned(),
            janela: botao.janela().to_owned(),
        }
    }
}

pub trait Acompanhante {
    fn andar(&self, passo: Andamento);
    /// Leva o cursor até onde a próxima ação vai acontecer e espera ele chegar.
    fn apontar(&self, onde: Option<Ponto>);
    /// `Ok` só com um Sim da pessoa. Qualquer outra coisa encerra o pedido.
    fn confirmar(&self, pergunta: Pergunta) -> Result<(), Falha>;
}
