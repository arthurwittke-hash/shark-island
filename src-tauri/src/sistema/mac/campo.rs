//! Preencher um campo pelo nome, sem apertar teclas: nada é enviado.

use super::elemento::Nativo;
use super::{janela, pagina};
use crate::agente::campo_sigiloso;
use crate::freio::Freio;
use crate::sistema::{App, CampoDeTela, Ponto};

struct CampoNativo {
    elemento: Nativo,
    nome: String,
}

pub fn achar(
    app: &App,
    nome: &str,
    formulario: &str,
    freio: &Freio,
) -> Result<Box<dyn CampoDeTela>, String> {
    let raiz = pagina::raiz(app, formulario, freio)?;
    let procurado = nome.trim().to_lowercase();
    let mut achados = Vec::new();
    janela::percorrer(&raiz, |elemento| {
        if eh_campo(elemento) && janela::rotulo(elemento).trim().to_lowercase() == procurado {
            achados.push(elemento.clone());
        }
        achados.len() < 2
    });
    match (achados.pop(), achados.is_empty()) {
        (Some(elemento), true) => Ok(Box::new(CampoNativo {
            nome: janela::rotulo(&elemento),
            elemento,
        })),
        (Some(_), false) => Err(format!("Há mais de um campo chamado {nome}.")),
        (None, _) => Err(format!("Não há um campo chamado {nome}.")),
    }
}

fn eh_campo(elemento: &Nativo) -> bool {
    matches!(
        elemento.texto("AXRole").as_deref(),
        Some("AXTextField" | "AXTextArea" | "AXComboBox")
    )
}

impl CampoDeTela for CampoNativo {
    fn onde(&self) -> Option<Ponto> {
        self.elemento.centro()
    }

    fn preencher(&self, valor: &str, freio: &Freio) -> Result<(), String> {
        let nome = &self.nome;
        if self.elemento.eh_senha() || campo_sigiloso(nome) {
            return Err("Bloqueado: não preencho senhas nem códigos.".into());
        }
        let antes = self.elemento.texto("AXValue").unwrap_or_default();
        if antes == valor {
            return Ok(());
        }
        if !antes.is_empty() {
            return Err(format!("O campo {nome} já tem texto e eu não apago."));
        }
        if !self.elemento.mudar_texto("AXValue", valor) {
            return Err(format!("O campo {nome} não aceitou o texto."));
        }
        janela::esperar(freio, || {
            self.elemento
                .texto("AXValue")
                .filter(|agora| agora == valor)
        })
        .map(drop)
        .ok_or_else(|| format!("Não consegui confirmar o campo {nome}."))
    }
}
