//! Encontrar e clicar em um botão pela Automação da Interface do Windows.

use super::elemento::{Acionamento, Automacao, Nativo, Visto};
use super::{janela, pagina};
use crate::freio::Freio;
use crate::sistema::{App, Botao, Papel, Ponto};

struct BotaoNativo {
    elemento: Nativo,
    papel: Papel,
    nome: String,
    janela: String,
}

pub fn achar(
    app: &App,
    nome: &str,
    formulario: &str,
    freio: &Freio,
) -> Result<Box<dyn Botao>, String> {
    let uia = Automacao::ligar()?;
    let (_, da_frente) = janela::em_foco(&uia, app, freio)?;
    let raiz = pagina::raiz(&uia, app, formulario, freio)?;
    let mut achados = Vec::new();
    janela::percorrer(&uia, &raiz, |elemento| {
        achados.extend(clicavel(elemento, nome));
        janela::Rumo::seguir_se(achados.len() < 2)
    });
    match (achados.pop(), achados.is_empty()) {
        (None, _) => Err(format!("Não há um botão chamado {nome} nesta janela.")),
        (Some(_), false) => Err(format!("Há mais de um botão chamado {nome}.")),
        (Some((elemento, papel, nome)), true) => Ok(Box::new(BotaoNativo {
            elemento,
            papel,
            nome,
            janela: da_frente.nome,
        })),
    }
}

/// Menus ficam de fora: abrir um deles prende o app até alguém escolher.
fn clicavel(elemento: &Visto, procurado: &str) -> Option<(Nativo, Papel, String)> {
    let papel = janela::papel(elemento)
        .filter(|papel| matches!(papel, Papel::Botao | Papel::Link | Papel::Opcao))?;
    let nome = &elemento.nome;
    let igual = nome.trim().to_lowercase() == procurado.trim().to_lowercase();
    (igual && !nome.trim().is_empty()).then(|| (elemento.nativo.clone(), papel, nome.clone()))
}

impl Botao for BotaoNativo {
    fn papel(&self) -> Papel {
        self.papel
    }

    fn nome(&self) -> &str {
        &self.nome
    }

    fn janela(&self) -> &str {
        &self.janela
    }

    fn onde(&self) -> Option<Ponto> {
        self.elemento.centro()
    }

    /// Entre a pergunta e o Sim, "Avançar" pode ter virado "Comprar".
    fn clicar(&self) -> Result<(), String> {
        let nome = &self.nome;
        if self.elemento.nome() != *nome {
            return Err(format!("O botão {nome} mudou antes do clique."));
        }
        if !self.elemento.ativo() {
            return Err(format!("O botão {nome} está desativado."));
        }
        match self.elemento.acionar() {
            Acionamento::Feito => Ok(()),
            Acionamento::SemConfirmacao => Err(format!(
                "Cliquei em {nome}, mas o app não confirmou. Não clique de novo: leia a janela."
            )),
            Acionamento::Recusado => Err(format!("O app não aceitou o clique em {nome}.")),
        }
    }
}
