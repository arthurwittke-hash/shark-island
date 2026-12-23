//! Encontra e abre apps pelo nome que a pessoa vê no Finder.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2_app_kit::{NSRunningApplication, NSWorkspace, NSWorkspaceOpenConfiguration};
use objc2_foundation::{NSArray, NSBundle, NSError, NSFileManager, NSString, NSURL};

use crate::freio::Freio;
use crate::sistema::{App, Instalado};
use crate::texto::{contem_palavras, normalizar};

const PASTAS: &[&str] = &[
    "/Applications",
    "/System/Applications",
    "/System/Applications/Utilities",
    "/System/Cryptexes/App/System/Applications",
    "/System/Library/CoreServices",
];
const PRAZO_PARA_ABRIR: Duration = Duration::from_secs(15);
const MAXIMO_DE_SUGESTOES: usize = 5;

type AoAbrir = DynBlock<dyn Fn(*mut NSRunningApplication, *mut NSError)>;

struct Candidato {
    caminho: PathBuf,
    nome: String,
}

impl Candidato {
    fn novo(caminho: PathBuf) -> Option<Self> {
        let texto = NSString::from_str(caminho.to_str()?);
        let visivel = NSFileManager::defaultManager().displayNameAtPath(&texto);
        let nome = visivel.to_string().trim_end_matches(".app").to_owned();
        Some(Self { caminho, nome })
    }

    /// "Editor de Texto" e "TextEdit" são o mesmo app.
    fn nomes(&self) -> [String; 2] {
        let arquivo = self.caminho.file_stem().unwrap_or_default();
        [
            normalizar(&self.nome),
            normalizar(&arquivo.to_string_lossy()),
        ]
    }

    fn instalado(self) -> Option<Instalado> {
        let caminho = self.caminho.to_str()?.to_owned();
        let pacote = NSBundle::bundleWithPath(&NSString::from_str(&caminho))?;
        Some(Instalado {
            nome: self.nome,
            identificador: pacote.bundleIdentifier()?.to_string(),
            caminho,
        })
    }
}

pub fn achar(nome: &str) -> Result<Instalado, String> {
    let procurado = normalizar(nome);
    if procurado.is_empty() {
        return Err("Diga o nome do app.".into());
    }
    let mut candidatos = candidatos();
    let exato = candidatos
        .iter()
        .position(|candidato| candidato.nomes().contains(&procurado));
    if let Some(posicao) = exato {
        return candidatos
            .swap_remove(posicao)
            .instalado()
            .ok_or_else(|| format!("O app {nome} está com defeito."));
    }
    Err(sem_app(nome, &procurado, &candidatos))
}

/// Não adivinha: só sugere, para o modelo escolher ou desistir.
fn sem_app(nome: &str, procurado: &str, candidatos: &[Candidato]) -> String {
    let parecidos: Vec<&str> = candidatos
        .iter()
        .filter(|candidato| {
            candidato.nomes().iter().any(|outro| {
                procurado
                    .split(' ')
                    .any(|parte| parte.len() > 2 && contem_palavras(outro, parte))
            })
        })
        .take(MAXIMO_DE_SUGESTOES)
        .map(|candidato| candidato.nome.as_str())
        .collect();
    if parecidos.is_empty() {
        return format!("O app {nome} não está instalado.");
    }
    format!("Não achei {nome}. Parecidos: {}.", parecidos.join(", "))
}

fn candidatos() -> Vec<Candidato> {
    let pessoais = std::env::home_dir().map(|casa| casa.join("Applications"));
    PASTAS
        .iter()
        .map(PathBuf::from)
        .chain(pessoais)
        .flat_map(|pasta| apps_em(&pasta))
        .filter_map(Candidato::novo)
        .collect()
}

/// Olha também um nível abaixo, onde alguns fabricantes guardam os seus.
fn apps_em(pasta: &Path) -> Vec<PathBuf> {
    let (apps, outros): (Vec<_>, Vec<_>) =
        conteudo(pasta).into_iter().partition(|item| eh_app(item));
    let internos = outros
        .iter()
        .filter(|item| item.is_dir())
        .flat_map(|item| conteudo(item))
        .filter(|item| eh_app(item));
    apps.into_iter().chain(internos).collect()
}

fn conteudo(pasta: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(pasta)
        .map(|itens| itens.flatten().map(|item| item.path()).collect())
        .unwrap_or_default()
}

fn eh_app(caminho: &Path) -> bool {
    caminho
        .extension()
        .is_some_and(|extensao| extensao == "app")
}

pub fn abrir(app: &Instalado, freio: &Freio) -> Result<App, String> {
    esperar_abrir(app, freio, |programa, opcoes, ao_abrir| {
        NSWorkspace::sharedWorkspace().openApplicationAtURL_configuration_completionHandler(
            programa,
            opcoes,
            Some(ao_abrir),
        );
    })
}

pub fn abrir_endereco(app: &Instalado, endereco: &str, freio: &Freio) -> Result<App, String> {
    let endereco =
        NSURL::URLWithString(&NSString::from_str(endereco)).ok_or("Endereço inválido.")?;
    esperar_abrir(app, freio, |programa, opcoes, ao_abrir| {
        NSWorkspace::sharedWorkspace()
            .openURLs_withApplicationAtURL_configuration_completionHandler(
                &NSArray::from_slice(&[&*endereco]),
                programa,
                opcoes,
                Some(ao_abrir),
            );
    })
}

fn esperar_abrir(
    app: &Instalado,
    freio: &Freio,
    pedir: impl FnOnce(&NSURL, &NSWorkspaceOpenConfiguration, &AoAbrir),
) -> Result<App, String> {
    let programa = NSURL::fileURLWithPath(&NSString::from_str(&app.caminho));
    let (envia, recebe) = channel();
    let ao_abrir = RcBlock::new(
        move |processo: *mut NSRunningApplication, _: *mut NSError| {
            // Seguro: o macOS entrega um ponteiro válido ou nulo durante o aviso.
            let processo = unsafe { processo.as_ref() }.map(|p| p.processIdentifier());
            let _ = envia.send(processo);
        },
    );
    pedir(
        &programa,
        &NSWorkspaceOpenConfiguration::configuration(),
        &ao_abrir,
    );
    let processo = freio
        .receber(&recebe, PRAZO_PARA_ABRIR)
        .flatten()
        .ok_or_else(|| format!("O macOS não conseguiu abrir {}.", app.nome))?;
    Ok(App {
        nome: app.nome.clone(),
        identificador: app.identificador.clone(),
        processo,
    })
}

/// O processo do app, se ele já estiver aberto.
pub fn processo_aberto(identificador: &str) -> Option<i32> {
    let identificador = NSString::from_str(identificador);
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&identificador)
        .firstObject()
        .map(|app| app.processIdentifier())
}

pub fn em_uso() -> Option<App> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    Some(App {
        nome: app.localizedName()?.to_string(),
        identificador: app.bundleIdentifier()?.to_string(),
        processo: app.processIdentifier(),
    })
}

/// Só para endereços fixos do nosso código.
pub fn abrir_pagina(endereco: &'static str) {
    let abriu = NSURL::URLWithString(&NSString::from_str(endereco))
        .is_some_and(|url| NSWorkspace::sharedWorkspace().openURL(&url));
    if !abriu {
        log::error!("o macOS não abriu {endereco}");
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acha_pelo_nome_do_arquivo_e_sugere_parecidos() {
        assert_eq!(
            achar("TextEdit").unwrap().identificador,
            "com.apple.TextEdit"
        );
        assert_eq!(achar("safari").unwrap().identificador, "com.apple.Safari");
        assert!(achar("App que não existe").is_err());
        assert!(achar("  ").is_err());
    }

    #[test]
    #[ignore = "o macOS só responde em português a um app que se declara em português"]
    fn acha_pelo_nome_em_portugues() {
        assert_eq!(
            achar("editor de texto").unwrap().identificador,
            "com.apple.TextEdit"
        );
        assert_eq!(achar("Notas").unwrap().identificador, "com.apple.Notes");
    }
}
