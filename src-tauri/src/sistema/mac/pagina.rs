//! No Safari, o app só enxerga o conteúdo do formulário de teste. Outras páginas,
//! a barra de endereço e o resto do navegador ficam de fora.

use std::sync::mpsc::channel;

use block2::RcBlock;
use objc2_app_kit::{NSRunningApplication, NSWorkspace, NSWorkspaceOpenConfiguration};
use objc2_foundation::{NSArray, NSError, NSString, NSURL};

use super::apps;
use super::elemento::Nativo;
use super::janela;
use crate::freio::Freio;
use crate::sistema::App;

pub const SAFARI: &str = "com.apple.Safari";

/// Onde o app procura campos e botões: a janela toda, ou só a página de teste no Safari.
pub fn raiz(app: &App, formulario: &str, freio: &Freio) -> Result<Nativo, String> {
    let janela = janela::em_foco(app, freio)?;
    if app.identificador != SAFARI {
        return Ok(janela);
    }
    janela::esperar(freio, || pagina_de_teste(&janela, formulario))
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

/// Abre o formulário de teste no Safari.
pub fn abrir(formulario: &str, freio: &Freio) -> Result<App, String> {
    if formulario.is_empty() {
        return Err("O formulário de teste não está disponível.".into());
    }
    let safari = apps::achar("Safari")?;
    let endereco =
        NSURL::URLWithString(&NSString::from_str(formulario)).ok_or("Endereço inválido.")?;
    let programa = NSURL::fileURLWithPath(&NSString::from_str(&safari.caminho));
    let (envia, recebe) = channel();
    let ao_abrir = RcBlock::new(
        move |processo: *mut NSRunningApplication, _: *mut NSError| {
            // Seguro: o macOS entrega um ponteiro válido ou nulo durante o aviso.
            let processo = unsafe { processo.as_ref() }.map(|p| p.processIdentifier());
            let _ = envia.send(processo);
        },
    );
    NSWorkspace::sharedWorkspace().openURLs_withApplicationAtURL_configuration_completionHandler(
        &NSArray::from_slice(&[&*endereco]),
        &programa,
        &NSWorkspaceOpenConfiguration::configuration(),
        Some(&ao_abrir),
    );
    let processo = freio
        .receber(&recebe, apps::PRAZO_PARA_ABRIR)
        .flatten()
        .ok_or("O macOS não conseguiu abrir o Safari.")?;
    let app = App {
        nome: safari.nome,
        identificador: safari.identificador,
        processo,
    };
    raiz(&app, formulario, freio)?;
    Ok(app)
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
