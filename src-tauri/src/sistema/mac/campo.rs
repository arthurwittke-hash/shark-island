//! Preencher um campo pelo nome, sem apertar teclas: nada é enviado.

use std::time::Duration;

use super::elemento::Nativo;
use super::{janela, pagina};
use crate::agente::campo_sigiloso;
use crate::freio::Freio;
use crate::sistema::{App, CampoDeTela, Ponto};

const LEITURAS: u32 = 10;
const ENTRE_LEITURAS: Duration = Duration::from_millis(100);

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

impl CampoNativo {
    fn valor(&self) -> String {
        self.elemento.texto("AXValue").unwrap_or_default()
    }

    /// A página leva um instante para mostrar o que foi escrito.
    fn ficou(&self, valor: &str, freio: &Freio) -> bool {
        (0..LEITURAS).any(|_| {
            let igual = self.valor() == valor;
            if !igual {
                freio.dormir(ENTRE_LEITURAS);
            }
            igual
        })
    }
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
        match self.valor() {
            atual if atual == valor => return Ok(()),
            atual if !atual.is_empty() => {
                return Err(format!("O campo {nome} já tem texto e eu não apago."));
            }
            _ => {}
        }
        // O código devolvido não basta: só vale o que se lê no campo depois.
        let direto = self.elemento.escrever_em("AXValue", valor);
        log::info!("campo: AXValue devolveu {direto}");
        if self.ficou(valor, freio) {
            return Ok(());
        }
        if self.valor().is_empty() && !freio.puxado() {
            let foco = self.elemento.focar();
            let pelo_cursor = self.elemento.escrever_em("AXSelectedText", valor);
            log::info!("campo: AXFocused devolveu {foco}, AXSelectedText devolveu {pelo_cursor}");
            if self.ficou(valor, freio) {
                return Ok(());
            }
        }
        Err(format!("O campo {nome} não aceitou o texto."))
    }
}
