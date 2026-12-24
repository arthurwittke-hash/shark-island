//! No Edge, o app só enxerga o conteúdo do formulário de teste. Outras páginas,
//! a barra de endereço e o resto do navegador ficam de fora.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::UIA_DocumentControlTypeId;
use windows::Win32::UI::WindowsAndMessaging::SetForegroundWindow;

use super::elemento::{Automacao, Visto};
use super::janela::{self, Rumo};
use super::{apps, ID_DO_NAVEGADOR, NAVEGADOR};
use crate::freio::Freio;
use crate::sistema::App;

const PROGRAMA: &str = "msedge";
/// O Edge pode estar abrindo pela primeira vez.
const RODADAS_DE_ESPERA: usize = 3;

/// Onde o app procura campos e botões: a janela toda, ou só a página de teste no Edge.
pub fn raiz(uia: &Automacao, app: &App, formulario: &str, freio: &Freio) -> Result<Visto, String> {
    if app.identificador != ID_DO_NAVEGADOR {
        return janela::em_foco(uia, app, freio).map(|(_, raiz)| raiz);
    }
    janela::esperar(freio, || na_frente(uia, formulario))
        .map(|(_, pagina)| pagina)
        .ok_or_else(|| "Bloqueado: no Edge, só mexo no formulário de teste.".into())
}

/// Só vale a janela do Edge que está na frente das outras dele.
fn na_frente(uia: &Automacao, formulario: &str) -> Option<(HWND, Visto)> {
    let janela = apps::janela_do_programa(PROGRAMA)?;
    let pagina = pagina_de_teste(uia, &uia.da_janela(janela)?, formulario)?;
    Some((janela, pagina))
}

/// As outras páginas não são nem percorridas.
fn pagina_de_teste(uia: &Automacao, janela: &Visto, formulario: &str) -> Option<Visto> {
    let mut pagina = None;
    janela::percorrer(uia, janela, |elemento| {
        if elemento.tipo != UIA_DocumentControlTypeId {
            return Rumo::Entrar;
        }
        if !mesma(&elemento.valor, formulario) {
            return Rumo::Pular;
        }
        pagina = Some(elemento.clone());
        Rumo::Parar
    });
    pagina
}

/// Só o endereço exato: nada de parecidos.
fn mesma(endereco: &str, formulario: &str) -> bool {
    !formulario.is_empty() && endereco == formulario
}

/// Mostra o formulário de teste no Edge. Se ele já está na frente, não abre de novo:
/// uma página nova viria vazia e esconderia o que já foi preenchido.
pub fn abrir(formulario: &str, freio: &Freio) -> Result<App, String> {
    if formulario.is_empty() {
        return Err("O formulário de teste não está disponível.".into());
    }
    let uia = Automacao::ligar()?;
    let mut achada = na_frente(&uia, formulario);
    if achada.is_none() && !freio.puxado() {
        apps::abrir_no_edge(formulario, freio)?;
        achada = (0..RODADAS_DE_ESPERA)
            .find_map(|_| janela::esperar(freio, || na_frente(&uia, formulario)));
    }
    let (janela, _) = achada.ok_or("O formulário de teste não apareceu no Edge.")?;
    let _ = unsafe { SetForegroundWindow(janela) };
    Ok(App {
        nome: NAVEGADOR.into(),
        identificador: ID_DO_NAVEGADOR.into(),
        processo: apps::processo_da(janela) as i32,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_o_endereco_exato_vale() {
        let certo = "http://127.0.0.1:5000/formulario";
        assert!(mesma(certo, certo));
        for outro in [
            "http://127.0.0.1:5001/formulario",
            "http://127.0.0.1:5000/formulario?x=1",
            "http://exemplo.com/formulario",
            "",
        ] {
            assert!(!mesma(outro, certo), "{outro}");
        }
        assert!(!mesma("", ""));
    }
}
