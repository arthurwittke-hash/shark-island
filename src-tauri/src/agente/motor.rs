//! O contrato entre o app e o modelo. Trocar de modelo é escrever outro `Motor`.

use serde::Serialize;
use serde_json::Value;

/// Uma ferramenta oferecida ao modelo.
pub struct Declaracao {
    pub nome: &'static str,
    pub descricao: &'static str,
    /// JSON Schema dos argumentos.
    pub parametros: Value,
}

/// O modelo pede para usar uma ferramenta.
#[derive(Clone, Debug, PartialEq)]
pub struct Chamada {
    pub id: String,
    pub nome: String,
    pub argumentos: Value,
}

/// O que aconteceu com uma chamada. `Err` explica ao modelo por que não deu.
#[derive(Clone, Debug, PartialEq)]
pub struct Retorno {
    pub id: String,
    pub nome: String,
    pub resultado: Result<String, String>,
}

#[derive(Debug, PartialEq)]
pub enum Entrada {
    Pedido(String),
    Retornos(Vec<Retorno>),
}

#[derive(Debug, PartialEq)]
pub enum Passo {
    Chamadas(Vec<Chamada>),
    Fim(String),
}

/// Por que o pedido parou. A interface traduz cada caso para uma frase.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Falha {
    AvisoPendente,
    SemChave,
    SemPermissao,
    PedidoInvalido,
    JaTrabalhando,
    SemInternet,
    ChaveRecusada,
    ContaNaoVerificada,
    LimiteGratis,
    ServicoOcupado,
    RespostaEstranha,
    PassosDemais,
    CofreFechado,
    /// A pessoa apertou Parar.
    Parado,
    /// A pessoa respondeu Não.
    Negado,
    SemResposta,
}

pub trait Motor {
    fn avancar(&mut self, entrada: Entrada) -> Result<Passo, Falha>;
}
