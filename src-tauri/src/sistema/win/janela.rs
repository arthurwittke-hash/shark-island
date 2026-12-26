//! Ler e escrever na janela de um app pela Automação da Interface do Windows.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::WindowsAndMessaging::{
    GetMenu, GetMenuItemCount, GetMenuItemID, GetMenuState, GetMenuStringW, GetSubMenu,
    PostMessageW, HMENU, MF_BYPOSITION, MF_DISABLED, MF_GRAYED, WM_COMMAND,
};

use super::apps;
use super::elemento::{mesmas_linhas, Acionamento, Automacao, Visto};
use super::pagina;
use crate::agente::campo_sigiloso;
use crate::freio::Freio;
use crate::sistema::{App, Elemento, Papel, Ponto};

const ESPERA_MAXIMA: Duration = Duration::from_secs(6);
const ENTRE_TENTATIVAS: Duration = Duration::from_millis(100);
const FUNDURA_MAXIMA: usize = 40;
const MAXIMO_VISITADO: usize = 1_500;
const MAXIMO_LIDO: usize = 150;

/// O atalho não muda com o idioma, só o nome do item.
const ATALHO_DE_NOVO: &str = "\tctrl+n";
/// O botão "+" das abas, como no Bloco de Notas do Windows 11.
const BOTAO_DE_NOVA_ABA: &str = "AddButton";
const SEM_COMANDO: u32 = u32::MAX;

/// Janelas onde escrever seria rodar comandos, não importa o nome do app.
const TERMINAIS: [&str; 3] = [
    "consolewindowclass",
    "cascadia_hosting_window_class",
    "pseudoconsolewindow",
];

/// Um documento que já está em branco serve. Se havia texto, ele fica como estava.
pub fn novo_documento(app: &App, freio: &Freio) -> Result<(), String> {
    let uia = Automacao::ligar()?;
    let (janela, raiz) = em_foco(&uia, app, freio)?;
    if campo_vazio(&uia, app, &raiz).is_some() {
        return Ok(());
    }
    if freio.puxado() || !pedir_novo(&uia, janela, &raiz) {
        return Err(format!(
            "{} não tem uma opção de documento novo que eu conheça.",
            app.nome
        ));
    }
    esperar(freio, || {
        let raiz = uia.da_janela(da_frente(app.processo)?)?;
        campo_vazio(&uia, app, &raiz)
    })
    .map(drop)
    .ok_or_else(|| {
        format!(
            "{} não mostrou um documento em branco. Ele pode estar perguntando se salva o anterior.",
            app.nome
        )
    })
}

fn pedir_novo(uia: &Automacao, janela: HWND, raiz: &Visto) -> bool {
    if let Some(comando) = comando_novo(janela) {
        let comando = WPARAM(comando as usize);
        return unsafe { PostMessageW(Some(janela), WM_COMMAND, comando, LPARAM(0)) }.is_ok();
    }
    let mut botao = None;
    percorrer(uia, raiz, |elemento| {
        if elemento.tipo == UIA_ButtonControlTypeId && elemento.codigo == BOTAO_DE_NOVA_ABA {
            botao = Some(elemento.nativo.clone());
        }
        Rumo::seguir_se(botao.is_none())
    });
    botao.is_some_and(|botao| botao.acionar() != Acionamento::Recusado)
}

/// O item com Ctrl+N nos menus clássicos, lido sem abrir nenhum menu.
fn comando_novo(janela: HWND) -> Option<u32> {
    let barra = unsafe { GetMenu(janela) };
    itens(barra)
        .map(|posicao| unsafe { GetSubMenu(barra, posicao) })
        .find_map(|menu| {
            let posicao = itens(menu).find(|posicao| eh_novo(menu, *posicao))?;
            Some(unsafe { GetMenuItemID(menu, posicao) }).filter(|comando| *comando != SEM_COMANDO)
        })
}

fn itens(menu: HMENU) -> std::ops::Range<i32> {
    let quantos = if menu.is_invalid() {
        0
    } else {
        unsafe { GetMenuItemCount(Some(menu)) }
    };
    0..quantos.max(0)
}

fn eh_novo(menu: HMENU, posicao: i32) -> bool {
    let mut texto = [0_u16; 128];
    let posicao = posicao as u32;
    let letras = unsafe { GetMenuStringW(menu, posicao, Some(&mut texto), MF_BYPOSITION) };
    let nome = String::from_utf16_lossy(&texto[..letras.max(0) as usize]).to_lowercase();
    let apagado = (MF_GRAYED | MF_DISABLED).0;
    nome.ends_with(ATALHO_DE_NOVO)
        && unsafe { GetMenuState(menu, posicao, MF_BYPOSITION) } & apagado == 0
}

pub fn onde_escrever(app: &App, freio: &Freio) -> Option<Ponto> {
    let uia = Automacao::ligar().ok()?;
    let (_, raiz) = em_foco(&uia, app, freio).ok()?;
    campo_de_escrita(&uia, app, &raiz)?.nativo.centro()
}

/// Só escreve em campo vazio: assim nada do que já existia pode ser apagado.
pub fn escrever(app: &App, texto: &str, freio: &Freio) -> Result<(), String> {
    let uia = Automacao::ligar()?;
    let (_, raiz) = em_foco(&uia, app, freio)?;
    let campo = esperar(freio, || campo_de_escrita(&uia, app, &raiz))
        .ok_or_else(|| format!("Não há um campo de texto para escrever em {}.", app.nome))?;
    if campo.nativo.eh_senha() || campo_sigiloso(&campo.nome) {
        return Err("Bloqueado: não escrevo em campos de senha ou código.".into());
    }
    match campo.nativo.texto() {
        Some(antes) if antes.is_empty() => {}
        Some(_) => {
            return Err(format!(
                "Já há texto em {}. Use novo_documento antes: eu só escrevo em campo vazio.",
                app.nome
            ))
        }
        None => return Err(format!("Não consigo ler o campo de {}.", app.nome)),
    }
    if freio.puxado() || !campo.nativo.escrever(texto) {
        return Err(format!("{} não aceitou o texto.", app.nome));
    }
    let esperado = mesmas_linhas(texto);
    esperar(freio, || {
        campo.nativo.texto().filter(|agora| *agora == esperado)
    })
    .map(drop)
    .ok_or_else(|| format!("Não consegui confirmar o texto em {}.", app.nome))
}

fn campo_vazio(uia: &Automacao, app: &App, raiz: &Visto) -> Option<Visto> {
    campo_de_escrita(uia, app, raiz)
        .filter(|campo| campo.nativo.texto().is_some_and(|texto| texto.is_empty()))
}

/// Onde o cursor de texto está. Se ele estiver em outro app, vale o único campo da janela.
fn campo_de_escrita(uia: &Automacao, app: &App, raiz: &Visto) -> Option<Visto> {
    let com_teclado = uia
        .com_teclado()
        .filter(|campo| campo.nativo.processo() == Some(app.processo) && eh_campo(campo));
    if com_teclado.is_some() {
        return com_teclado;
    }
    let mut campos = Vec::new();
    percorrer(uia, raiz, |elemento| {
        if eh_campo(elemento) {
            campos.push(elemento.clone());
        }
        Rumo::seguir_se(campos.len() < 2)
    });
    let unico = campos.pop();
    unico.filter(|_| campos.is_empty())
}

/// Um documento só de leitura, como uma página da internet, não é campo.
pub fn eh_campo(elemento: &Visto) -> bool {
    [UIA_EditControlTypeId, UIA_DocumentControlTypeId].contains(&elemento.tipo)
        && !elemento.so_leitura
}

pub fn ler(app: &App, formulario: &str, freio: &Freio) -> Result<Vec<Elemento>, String> {
    let uia = Automacao::ligar()?;
    let mut lidos = Vec::new();
    percorrer(
        &uia,
        &pagina::raiz(&uia, app, formulario, freio)?,
        |elemento| {
            lidos.extend(traduzir(elemento));
            Rumo::seguir_se(lidos.len() < MAXIMO_LIDO && !freio.puxado())
        },
    );
    Ok(lidos)
}

/// A janela da frente do app, e só dele.
pub fn em_foco(uia: &Automacao, app: &App, freio: &Freio) -> Result<(HWND, Visto), String> {
    let (janela, raiz) = esperar(freio, || {
        let janela = da_frente(app.processo)?;
        Some((janela, uia.da_janela(janela)?))
    })
    .ok_or_else(|| format!("{} não tem uma janela aberta.", app.nome))?;
    if TERMINAIS.contains(&apps::classe(janela).to_lowercase().as_str()) {
        return Err("Bloqueado: não mexo em janelas de comandos.".into());
    }
    Ok((janela, raiz))
}

fn da_frente(processo: i32) -> Option<HWND> {
    apps::janela_do_processo(processo as u32)
}

/// O que fazer depois de visitar um elemento.
#[derive(Clone, Copy, PartialEq)]
pub enum Rumo {
    Entrar,
    /// Segue adiante sem olhar o que há dentro dele.
    Pular,
    Parar,
}

impl Rumo {
    pub fn seguir_se(seguir: bool) -> Self {
        if seguir {
            Self::Entrar
        } else {
            Self::Parar
        }
    }
}

/// Visita a janela na ordem da tela. Campos de senha nem chegam a ser visitados.
pub fn percorrer(uia: &Automacao, raiz: &Visto, mut visitar: impl FnMut(&Visto) -> Rumo) {
    let mut fila = vec![(raiz.clone(), 0)];
    let mut visitados = 0;
    while let Some((elemento, fundura)) = fila.pop() {
        visitados += 1;
        if visitados > MAXIMO_VISITADO {
            break;
        }
        if elemento.senha {
            continue;
        }
        let rumo = visitar(&elemento);
        if rumo == Rumo::Parar {
            break;
        }
        if rumo == Rumo::Entrar && fundura < FUNDURA_MAXIMA {
            // Ao contrário, porque o último a entrar é o primeiro a sair.
            let filhos = uia.filhos(&elemento.nativo).into_iter().rev();
            fila.extend(filhos.map(|filho| (filho, fundura + 1)));
        }
    }
}

fn traduzir(elemento: &Visto) -> Option<Elemento> {
    let papel = papel(elemento)?;
    // Alguns editores só entregam o texto quando perguntados diretamente.
    let valor = match papel {
        Papel::Campo if elemento.valor.is_empty() => elemento.nativo.texto().unwrap_or_default(),
        Papel::Campo => mesmas_linhas(&elemento.valor),
        _ => String::new(),
    };
    let lido = Elemento {
        papel,
        nome: elemento.nome.clone(),
        valor,
    };
    (!lido.nome.is_empty() || !lido.valor.is_empty()).then_some(lido)
}

#[allow(non_upper_case_globals, reason = "os nomes são do Windows")]
pub fn papel(elemento: &Visto) -> Option<Papel> {
    if eh_campo(elemento) {
        return Some(Papel::Campo);
    }
    Some(match elemento.tipo {
        UIA_WindowControlTypeId | UIA_DocumentControlTypeId => Papel::Titulo,
        UIA_TextControlTypeId | UIA_EditControlTypeId => Papel::Texto,
        UIA_ButtonControlTypeId => Papel::Botao,
        UIA_HyperlinkControlTypeId => Papel::Link,
        UIA_CheckBoxControlTypeId | UIA_RadioButtonControlTypeId => Papel::Opcao,
        UIA_MenuItemControlTypeId | UIA_SplitButtonControlTypeId | UIA_ComboBoxControlTypeId => {
            Papel::Menu
        }
        _ => return None,
    })
}

/// Janelas e campos demoram um instante para aparecer. Parar interrompe a espera.
pub fn esperar<T>(freio: &Freio, mut tentar: impl FnMut() -> Option<T>) -> Option<T> {
    let limite = Instant::now() + ESPERA_MAXIMA;
    while !freio.puxado() {
        if let Some(achado) = tentar() {
            return Some(achado);
        }
        if Instant::now() >= limite {
            return None;
        }
        freio.dormir(ENTRE_TENTATIVAS);
    }
    None
}
