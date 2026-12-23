//! Preencher um campo pelo nome, sem apertar teclas: nada é enviado.
//!
//! O WebKit escreve onde o cursor está e responde "certo" mesmo sem escrever. Por isso
//! o cursor vai antes, é conferido, e só vale o que se lê no campo depois.

use std::time::Duration;

use super::elemento::Nativo;
use super::{janela, pagina};
use crate::agente::campo_sigiloso;
use crate::freio::Freio;
use crate::sistema::{App, CampoDeTela, Ponto};

/// Uma página que recarrega troca todos os campos. Aí ele é procurado de novo.
const TENTATIVAS: u32 = 3;
const LEITURAS: u32 = 15;
const ENTRE_LEITURAS: Duration = Duration::from_millis(100);

struct CampoNativo {
    app: App,
    nome: String,
    formulario: String,
    elemento: Nativo,
}

enum Escrita {
    Feita,
    /// A página trocou no meio do caminho.
    CampoSumiu,
}

pub fn achar(
    app: &App,
    nome: &str,
    formulario: &str,
    freio: &Freio,
) -> Result<Box<dyn CampoDeTela>, String> {
    Ok(Box::new(CampoNativo {
        elemento: procurar(app, nome, formulario, freio)?,
        app: app.clone(),
        nome: nome.to_owned(),
        formulario: formulario.to_owned(),
    }))
}

fn procurar(app: &App, nome: &str, formulario: &str, freio: &Freio) -> Result<Nativo, String> {
    let mut achados = Ok(Vec::new());
    // Uma página que acabou de abrir pode ainda não ter os campos.
    repetir(freio, || {
        achados = pagina::raiz(app, formulario, freio).map(|raiz| campos_chamados(&raiz, nome));
        !matches!(&achados, Ok(nenhum) if nenhum.is_empty())
    });
    let mut achados = achados?;
    match (achados.pop(), achados.is_empty()) {
        (Some(elemento), true) => Ok(elemento),
        (Some(_), false) => Err(format!("Há mais de um campo chamado {nome}.")),
        (None, _) => Err(format!("Não há um campo chamado {nome}.")),
    }
}

fn campos_chamados(raiz: &Nativo, nome: &str) -> Vec<Nativo> {
    let procurado = nome.trim().to_lowercase();
    let mut achados = Vec::new();
    janela::percorrer(raiz, |elemento| {
        if eh_campo(elemento) && janela::rotulo(elemento).trim().to_lowercase() == procurado {
            achados.push(elemento.clone());
        }
        achados.len() < 2
    });
    achados
}

fn eh_campo(elemento: &Nativo) -> bool {
    matches!(
        elemento.texto("AXRole").as_deref(),
        Some("AXTextField" | "AXTextArea" | "AXComboBox")
    )
}

/// Repete até `pronto` devolver `true`, por no máximo um segundo e meio.
fn repetir(freio: &Freio, mut pronto: impl FnMut() -> bool) -> bool {
    (0..LEITURAS).any(|_| {
        let agora = pronto();
        if !agora {
            freio.dormir(ENTRE_LEITURAS);
        }
        agora
    })
}

impl CampoNativo {
    fn escrever(&self, campo: &Nativo, valor: &str, freio: &Freio) -> Result<Escrita, String> {
        let nome = &self.nome;
        if !campo.existe() {
            return Ok(Escrita::CampoSumiu);
        }
        if campo.eh_senha() {
            return Err("Bloqueado: não preencho senhas nem códigos.".into());
        }
        let atual = || campo.texto("AXValue").unwrap_or_default();
        if atual() == valor {
            return Ok(Escrita::Feita);
        }
        if !atual().is_empty() {
            return Err(format!("O campo {nome} já tem texto e eu não apago."));
        }
        // Com o cursor em outro lugar, o texto cairia lá.
        let focou = campo.focar();
        let no_campo = repetir(freio, || self.com_cursor(campo));
        let escreveu = no_campo && !freio.puxado() && campo.mudar_texto("AXValue", valor);
        let conferido = escreveu && repetir(freio, || atual() == valor);
        log::info!(
            "campo: focou={focou} cursor={no_campo} escreveu={escreveu} conferido={conferido}"
        );
        match (conferido, campo.existe(), no_campo) {
            (true, ..) => Ok(Escrita::Feita),
            (_, false, _) => Ok(Escrita::CampoSumiu),
            (.., false) => Err(format!("Não consegui pôr o cursor no campo {nome}.")),
            _ => Err(format!("O campo {nome} não aceitou o texto.")),
        }
    }

    fn com_cursor(&self, campo: &Nativo) -> bool {
        campo.ligado("AXFocused") == Some(true)
            || Nativo::do_app(self.app.processo)
                .elemento("AXFocusedUIElement")
                .is_some_and(|focado| focado == *campo)
    }
}

impl CampoDeTela for CampoNativo {
    fn onde(&self) -> Option<Ponto> {
        self.elemento.centro()
    }

    fn preencher(&self, valor: &str, freio: &Freio) -> Result<(), String> {
        if campo_sigiloso(&self.nome) {
            return Err("Bloqueado: não preencho senhas nem códigos.".into());
        }
        let mut campo = self.elemento.clone();
        for _ in 0..TENTATIVAS {
            match self.escrever(&campo, valor, freio)? {
                Escrita::Feita => return Ok(()),
                Escrita::CampoSumiu => {
                    log::info!("campo: a página mudou, procurando de novo");
                    campo = procurar(&self.app, &self.nome, &self.formulario, freio)?;
                }
            }
        }
        Err("A página não parou de mudar.".into())
    }
}
