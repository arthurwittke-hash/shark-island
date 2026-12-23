//! Ler e escrever na janela de um app pela API de Acessibilidade.

use std::thread;
use std::time::{Duration, Instant};

use objc2_core_foundation::CFRange;

use super::elemento::Nativo;
use crate::agente::campo_sigiloso;
use crate::sistema::{App, Elemento, Papel, Ponto};

const ESPERA_MAXIMA: Duration = Duration::from_secs(6);
const ENTRE_TENTATIVAS: Duration = Duration::from_millis(100);
const FUNDURA_MAXIMA: usize = 40;
const MAXIMO_VISITADO: usize = 1_500;
const MAXIMO_LIDO: usize = 150;
/// Só Command, sem Shift, Option ou Control.
const SO_COMMAND: i64 = 0;

/// Aciona o item de menu com o atalho Command + N, em qualquer idioma.
pub fn novo_documento(app: &App) -> Result<(), String> {
    let nativo = Nativo::do_app(app.processo);
    let (_, item) = esperar(|| {
        nativo
            .elemento("AXMenuBar")
            .and_then(|barra| menu_novo(&barra))
    })
    .ok_or_else(|| format!("{} não tem a opção de criar um documento novo.", app.nome))?;
    if !item.acionar() {
        return Err(format!("{} não aceitou criar um documento.", app.nome));
    }
    esperar(|| campo_vazio(&nativo))
        .map(drop)
        .ok_or_else(|| format!("{} não mostrou um documento em branco.", app.nome))
}

/// Onde está o menu que tem o "Novo". O item em si só existe na tela com o menu aberto.
pub fn onde_criar(app: &App) -> Option<Ponto> {
    let nativo = Nativo::do_app(app.processo);
    let (menu, _) = esperar(|| {
        nativo
            .elemento("AXMenuBar")
            .and_then(|barra| menu_novo(&barra))
    })?;
    menu.centro()
}

pub fn onde_escrever(app: &App) -> Option<Ponto> {
    let nativo = Nativo::do_app(app.processo);
    let campo = esperar(|| campo_com_cursor(&nativo))?;
    (!campo.eh_senha()).then(|| campo.centro())?
}

/// O menu da barra e, dentro dele, o item com o atalho Command + N.
fn menu_novo(barra: &Nativo) -> Option<(Nativo, Nativo)> {
    barra.filhos().into_iter().find_map(|menu| {
        let item = menu
            .filhos()
            .iter()
            .flat_map(Nativo::filhos)
            .find(eh_novo)?;
        Some((menu, item))
    })
}

fn eh_novo(item: &Nativo) -> bool {
    item.texto("AXMenuItemCmdChar").as_deref() == Some("N")
        && item.numero("AXMenuItemCmdModifiers") == Some(SO_COMMAND)
        && item.ligado("AXEnabled") != Some(false)
}

fn campo_vazio(app: &Nativo) -> Option<Nativo> {
    campo_com_cursor(app)
        .filter(|campo| campo.texto("AXValue").is_none_or(|texto| texto.is_empty()))
}

pub fn escrever(app: &App, texto: &str) -> Result<(), String> {
    let nativo = Nativo::do_app(app.processo);
    let campo = esperar(|| campo_com_cursor(&nativo))
        .ok_or_else(|| format!("Não há campo de texto com o cursor em {}.", app.nome))?;
    if campo.eh_senha() || campo_sigiloso(&rotulo(&campo)) {
        return Err("Bloqueado: não escrevo em campos de senha ou código.".into());
    }
    preservar_selecao(&campo)?;
    let antes = campo.texto("AXValue").unwrap_or_default();
    if !campo.mudar_texto("AXSelectedText", texto) {
        return Err(format!("{} não aceitou o texto.", app.nome));
    }
    esperar(|| {
        campo
            .texto("AXValue")
            .filter(|agora| *agora != antes && agora.contains(texto))
    })
    .map(drop)
    .ok_or_else(|| format!("Não consegui confirmar o texto em {}.", app.nome))
}

/// Escrever trocaria o texto selecionado. O cursor vai para o fim dele antes.
fn preservar_selecao(campo: &Nativo) -> Result<(), String> {
    let livre = match campo.selecao() {
        Some(trecho) if trecho.length > 0 => campo.selecionar(CFRange {
            location: trecho.location + trecho.length,
            length: 0,
        }),
        Some(_) => true,
        None => campo
            .texto("AXSelectedText")
            .is_none_or(|texto| texto.is_empty()),
    };
    livre
        .then_some(())
        .ok_or_else(|| "Há texto selecionado e escrever apagaria ele.".into())
}

fn campo_com_cursor(app: &Nativo) -> Option<Nativo> {
    app.elemento("AXFocusedUIElement").filter(|elemento| {
        matches!(
            elemento.texto("AXRole").as_deref(),
            Some("AXTextArea" | "AXTextField" | "AXComboBox")
        )
    })
}

pub fn ler(app: &App) -> Result<Vec<Elemento>, String> {
    let nativo = Nativo::do_app(app.processo);
    let janela = esperar(|| {
        nativo
            .elemento("AXFocusedWindow")
            .or_else(|| nativo.elemento("AXMainWindow"))
    })
    .ok_or_else(|| format!("{} não tem uma janela aberta.", app.nome))?;
    let mut lidos = Vec::new();
    let mut fila = vec![(janela, 0)];
    let mut visitados = 0;
    while let Some((elemento, fundura)) = fila.pop() {
        visitados += 1;
        if visitados > MAXIMO_VISITADO || lidos.len() >= MAXIMO_LIDO {
            break;
        }
        if elemento.eh_senha() {
            continue;
        }
        lidos.extend(traduzir(&elemento));
        if fundura < FUNDURA_MAXIMA {
            // Ao contrário, porque o último a entrar é o primeiro a sair.
            fila.extend(
                elemento
                    .filhos()
                    .into_iter()
                    .rev()
                    .map(|filho| (filho, fundura + 1)),
            );
        }
    }
    Ok(lidos)
}

fn traduzir(elemento: &Nativo) -> Option<Elemento> {
    let papel = match elemento.texto("AXRole")?.as_str() {
        "AXWindow" | "AXHeading" => Papel::Titulo,
        "AXStaticText" => Papel::Texto,
        "AXTextField" | "AXTextArea" | "AXComboBox" => Papel::Campo,
        "AXButton" => Papel::Botao,
        "AXLink" => Papel::Link,
        "AXCheckBox" | "AXRadioButton" => Papel::Opcao,
        "AXPopUpButton" | "AXMenuButton" => Papel::Menu,
        _ => return None,
    };
    let lido = Elemento {
        papel,
        nome: rotulo(elemento),
        valor: elemento.texto("AXValue").unwrap_or_default(),
    };
    (!lido.nome.is_empty() || !lido.valor.is_empty()).then_some(lido)
}

fn rotulo(elemento: &Nativo) -> String {
    ["AXTitle", "AXDescription", "AXPlaceholderValue"]
        .into_iter()
        .filter_map(|nome| elemento.texto(nome))
        .find(|texto| !texto.trim().is_empty())
        .unwrap_or_default()
}

/// Janelas e campos demoram um instante para aparecer.
fn esperar<T>(mut tentar: impl FnMut() -> Option<T>) -> Option<T> {
    let limite = Instant::now() + ESPERA_MAXIMA;
    loop {
        if let Some(achado) = tentar() {
            return Some(achado);
        }
        if Instant::now() >= limite {
            return None;
        }
        thread::sleep(ENTRE_TENTATIVAS);
    }
}
