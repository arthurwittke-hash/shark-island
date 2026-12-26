//! Preencher um campo pelo nome, sem apertar teclas: nada é enviado.

use super::elemento::{mesmas_linhas, Automacao, Nativo, Visto};
use super::{janela, pagina};
use crate::agente::campo_sigiloso;
use crate::freio::Freio;
use crate::sistema::{App, CampoDeTela, Ponto};

struct CampoNativo {
    nome: String,
    elemento: Nativo,
}

pub fn achar(
    app: &App,
    nome: &str,
    formulario: &str,
    freio: &Freio,
) -> Result<Box<dyn CampoDeTela>, String> {
    let uia = Automacao::ligar()?;
    let mut achados = Ok(Vec::new());
    // Uma página que acabou de abrir pode ainda não ter os campos.
    janela::esperar(freio, || {
        achados = pagina::raiz(&uia, app, formulario, freio)
            .map(|raiz| campos_chamados(&uia, &raiz, nome));
        (!matches!(&achados, Ok(nenhum) if nenhum.is_empty())).then_some(())
    });
    let mut achados = achados?;
    match (achados.pop(), achados.is_empty()) {
        (Some(elemento), true) => Ok(Box::new(CampoNativo {
            nome: nome.to_owned(),
            elemento,
        })),
        (Some(_), false) => Err(format!("Há mais de um campo chamado {nome}.")),
        (None, _) => Err(format!("Não há um campo chamado {nome}.")),
    }
}

fn campos_chamados(uia: &Automacao, raiz: &Visto, nome: &str) -> Vec<Nativo> {
    let procurado = nome.trim().to_lowercase();
    let mut achados = Vec::new();
    janela::percorrer(uia, raiz, |elemento| {
        if janela::eh_campo(elemento) && elemento.nome.trim().to_lowercase() == procurado {
            achados.push(elemento.nativo.clone());
        }
        janela::Rumo::seguir_se(achados.len() < 2)
    });
    achados
}

impl CampoDeTela for CampoNativo {
    fn onde(&self) -> Option<Ponto> {
        self.elemento.centro()
    }

    fn preencher(&self, valor: &str, freio: &Freio) -> Result<(), String> {
        let (nome, campo) = (&self.nome, &self.elemento);
        if !campo.existe() {
            return Err(format!("O campo {nome} sumiu da tela."));
        }
        if campo.eh_senha() || campo_sigiloso(nome) || campo_sigiloso(&campo.nome()) {
            return Err("Bloqueado: não preencho senhas nem códigos.".into());
        }
        let esperado = mesmas_linhas(valor);
        match campo.texto() {
            Some(atual) if atual == esperado => return Ok(()),
            Some(atual) if atual.is_empty() => {}
            Some(_) => return Err(format!("O campo {nome} já tem texto e eu não apago.")),
            None => return Err(format!("Não consigo ler o campo {nome}.")),
        }
        if freio.puxado() || !campo.escrever(valor) {
            return Err(format!("O campo {nome} não aceitou o texto."));
        }
        janela::esperar(freio, || campo.texto().filter(|agora| *agora == esperado))
            .map(drop)
            .ok_or_else(|| format!("Não consegui confirmar o texto no campo {nome}."))
    }
}
