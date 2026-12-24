//! No Safari, o app só enxerga o conteúdo do formulário de teste. Outras páginas,
//! a barra de endereço e o resto do navegador ficam de fora.

use super::apps;
use super::elemento::Nativo;
use super::janela;
use super::ID_DO_NAVEGADOR;
use crate::freio::Freio;
use crate::sistema::App;

/// Onde o app procura campos e botões: a janela toda, ou só a página de teste no Safari.
pub fn raiz(app: &App, formulario: &str, freio: &Freio) -> Result<Nativo, String> {
    if app.identificador != ID_DO_NAVEGADOR {
        return janela::em_foco(app, freio);
    }
    // A página pode abrir numa janela nova, por isso a da frente é relida a cada vez.
    let safari = Nativo::do_app(app.processo);
    janela::esperar(freio, || {
        pagina_de_teste(&janela::da_frente(&safari)?, formulario)
    })
    .ok_or_else(|| "Bloqueado: no Safari, só mexo no formulário de teste.".into())
}

fn pagina_de_teste(janela: &Nativo, formulario: &str) -> Option<Nativo> {
    let mut pagina = None;
    janela::percorrer(janela, |elemento| {
        let eh_pagina = elemento.texto("AXRole").as_deref() == Some("AXWebArea");
        if eh_pagina
            && elemento
                .endereco("AXURL")
                .is_some_and(|url| mesma(&url, formulario))
        {
            pagina = Some(elemento.clone());
        }
        pagina.is_none()
    });
    pagina
}

/// Só o endereço exato: nada de parecidos.
fn mesma(endereco: &str, formulario: &str) -> bool {
    !formulario.is_empty() && endereco == formulario
}

/// Mostra o formulário de teste no Safari. Se ele já está na frente, não abre de novo:
/// o Safari recarregaria a página e apagaria o que já foi preenchido.
pub fn abrir(formulario: &str, freio: &Freio) -> Result<App, String> {
    if formulario.is_empty() {
        return Err("O formulário de teste não está disponível.".into());
    }
    let safari = apps::achar("Safari")?;
    let app = if ja_na_frente(formulario) {
        apps::abrir(&safari, freio)?
    } else {
        apps::abrir_endereco(&safari, formulario, freio)?
    };
    raiz(&app, formulario, freio)?;
    Ok(app)
}

fn ja_na_frente(formulario: &str) -> bool {
    apps::processo_aberto(ID_DO_NAVEGADOR)
        .and_then(|processo| janela::da_frente(&Nativo::do_app(processo)))
        .is_some_and(|janela| pagina_de_teste(&janela, formulario).is_some())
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
