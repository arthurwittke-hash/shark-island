//! Motor da Gemini API, pelo endereço `interactions`.
//! Formato: <https://ai.google.dev/gemini-api/docs/function-calling>

use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};
use ureq::http::Response;
use ureq::{Agent, Body};

use super::motor::{Chamada, Declaracao, Entrada, Falha, Motor, Passo, Retorno};
use crate::freio::Freio;

/// Quanto o modelo se esforça, por escolha da pessoa. Todos cabem no plano grátis
/// (conferido em dezembro de 2026).
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Modo {
    /// Modelo menor, com um limite grátis só dele.
    Leve,
    #[default]
    Padrao,
    /// O mesmo modelo do padrão, pensando mais: mais lento e mais caro no limite.
    Arduo,
}

impl Modo {
    fn modelo(self) -> &'static str {
        match self {
            Self::Leve => "gemini-3.5-flash-lite",
            Self::Padrao | Self::Arduo => "gemini-helium",
        }
    }

    fn raciocinio(self) -> &'static str {
        match self {
            Self::Leve | Self::Padrao => "low",
            Self::Arduo => "high",
        }
    }
}
const SERVICO: &str = "https://generativelanguage.googleapis.com/v1beta";
const CABECALHO_DA_CHAVE: &str = "x-goog-api-key";
const PRAZO: Duration = Duration::from_secs(60);
const PAUSA_ANTES_DE_REPETIR: Duration = Duration::from_secs(2);
/// Duas tentativas inteiras, com folga.
const PRAZO_DA_PERGUNTA: Duration = Duration::from_secs(130);

pub struct Gemini {
    acesso: Acesso,
    freio: Freio,
    modo: Modo,
    instrucoes: &'static str,
    ferramentas: Value,
    /// A conversa fica só aqui: com `store: false` o Google não a guarda para continuar depois.
    conversa: Vec<Value>,
}

impl Gemini {
    pub fn novo(
        chave: String,
        instrucoes: &'static str,
        ferramentas: &[Declaracao],
        freio: Freio,
        modo: Modo,
    ) -> Self {
        Self {
            acesso: Acesso::novo(SERVICO, chave),
            freio,
            modo,
            instrucoes,
            ferramentas: ferramentas.iter().map(declarar).collect(),
            conversa: Vec::new(),
        }
    }

    /// Parar não espera o Google responder.
    fn perguntar(&self) -> Result<Value, Falha> {
        let (acesso, freio, corpo) = (self.acesso.clone(), self.freio.clone(), self.corpo());
        let resposta = self
            .freio
            .aguardar(PRAZO_DA_PERGUNTA, move || acesso.perguntar(&corpo, &freio));
        match resposta {
            _ if self.freio.puxado() => Err(Falha::Parado),
            Some(resposta) => resposta,
            None => Err(Falha::ServicoOcupado),
        }
    }

    fn corpo(&self) -> Value {
        json!({
            "model": self.modo.modelo(),
            "store": false,
            "system_instruction": self.instrucoes,
            "input": self.conversa,
            "tools": self.ferramentas,
            "generation_config": { "thinking_level": self.modo.raciocinio() },
        })
    }
}

impl Motor for Gemini {
    fn avancar(&mut self, entrada: Entrada) -> Result<Passo, Falha> {
        match entrada {
            Entrada::Pedido(texto) => self.conversa.push(json!({
                "type": "user_input",
                "content": [{ "type": "text", "text": texto }],
            })),
            Entrada::Retornos(retornos) => self.conversa.extend(retornos.iter().map(devolver)),
        }
        let resposta = self.perguntar()?;
        let passos = resposta["steps"]
            .as_array()
            .ok_or(Falha::RespostaEstranha)?;
        // Os passos voltam intactos na próxima pergunta: a assinatura do raciocínio exige.
        self.conversa.extend(passos.iter().cloned());
        ler_passos(passos)
    }
}

/// Confere a chave numa consulta que não gasta o limite de perguntas.
pub fn conferir_chave(chave: &str) -> Result<(), Falha> {
    Acesso::novo(SERVICO, chave.to_owned()).conferir()
}

fn declarar(ferramenta: &Declaracao) -> Value {
    json!({
        "type": "function",
        "name": ferramenta.nome,
        "description": ferramenta.descricao,
        "parameters": ferramenta.parametros,
    })
}

fn devolver(retorno: &Retorno) -> Value {
    let (texto, falhou) = match &retorno.resultado {
        Ok(texto) => (texto, false),
        Err(motivo) => (motivo, true),
    };
    json!({
        "type": "function_result",
        "name": retorno.nome,
        "call_id": retorno.id,
        "is_error": falhou,
        "result": [{ "type": "text", "text": texto }],
    })
}

fn ler_passos(passos: &[Value]) -> Result<Passo, Falha> {
    let do_tipo = |tipo: &'static str| passos.iter().filter(move |passo| passo["type"] == tipo);
    let chamadas: Vec<Chamada> = do_tipo("function_call").filter_map(ler_chamada).collect();
    if !chamadas.is_empty() {
        return Ok(Passo::Chamadas(chamadas));
    }
    let texto: String = do_tipo("model_output")
        .filter_map(|passo| passo["content"].as_array())
        .flatten()
        .filter_map(|parte| parte["text"].as_str())
        .collect();
    match texto.trim() {
        "" => Err(Falha::RespostaEstranha),
        texto => Ok(Passo::Fim(texto.to_owned())),
    }
}

fn ler_chamada(passo: &Value) -> Option<Chamada> {
    Some(Chamada {
        id: passo["id"].as_str()?.to_owned(),
        nome: passo["name"].as_str()?.to_owned(),
        argumentos: passo["arguments"].clone(),
    })
}

/// A conversa por HTTP. A chave só sai daqui no cabeçalho, nunca no endereço nem no log.
#[derive(Clone)]
struct Acesso {
    agente: Agent,
    servico: String,
    chave: String,
}

impl Acesso {
    fn novo(servico: &str, chave: String) -> Self {
        let agente = Agent::config_builder()
            .https_only(servico.starts_with("https:"))
            .http_status_as_error(false)
            .max_redirects(0)
            .timeout_global(Some(PRAZO))
            .build()
            .into();
        Self {
            agente,
            servico: servico.to_owned(),
            chave,
        }
    }

    fn perguntar(&self, corpo: &Value, freio: &Freio) -> Result<Value, Falha> {
        match self.perguntar_uma_vez(corpo) {
            Err(Falha::ServicoOcupado) => {
                freio.dormir(PAUSA_ANTES_DE_REPETIR);
                if freio.puxado() {
                    return Err(Falha::Parado);
                }
                self.perguntar_uma_vez(corpo)
            }
            resposta => resposta,
        }
    }

    fn perguntar_uma_vez(&self, corpo: &Value) -> Result<Value, Falha> {
        let resposta = self
            .agente
            .post(format!("{}/interactions", self.servico))
            .header(CABECALHO_DA_CHAVE, &self.chave)
            .send_json(corpo);
        ler_resposta(resposta)
    }

    fn conferir(&self) -> Result<(), Falha> {
        let resposta = self
            .agente
            .get(format!(
                "{}/models/{}",
                self.servico,
                Modo::default().modelo()
            ))
            .header(CABECALHO_DA_CHAVE, &self.chave)
            .call();
        ler_resposta(resposta).map(drop)
    }
}

fn ler_resposta(resposta: Result<Response<Body>, ureq::Error>) -> Result<Value, Falha> {
    let mut resposta = resposta.map_err(|_| Falha::SemInternet)?;
    let codigo = resposta.status().as_u16();
    if codigo == 200 {
        return resposta
            .body_mut()
            .read_json()
            .map_err(|_| Falha::RespostaEstranha);
    }
    let detalhes = resposta.body_mut().read_to_string().unwrap_or_default();
    let falha = classificar(codigo, &detalhes);
    // Só o código: os detalhes podem repetir trechos do que foi enviado.
    log::warn!("o Gemini respondeu {codigo}: {falha:?}");
    Err(falha)
}

fn classificar(codigo: u16, detalhes: &str) -> Falha {
    let menciona = |trecho: &str| detalhes.contains(trecho);
    match codigo {
        429 => Falha::LimiteGratis,
        403 if menciona("VERIFICATION_REQUIRED") || menciona("must be verified") => {
            Falha::ContaNaoVerificada
        }
        401 | 403 => Falha::ChaveRecusada,
        400 if menciona("API_KEY_INVALID") => Falha::ChaveRecusada,
        408 | 500..=599 => Falha::ServicoOcupado,
        _ => Falha::RespostaEstranha,
    }
}

#[cfg(test)]
#[path = "gemini_testes.rs"]
mod testes;
