//! O botão "Controlar PC": liga a interface ao agente.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::agente::gemini::{self, Gemini};
use crate::agente::motor::Falha;
use crate::agente::{self, Desfecho, INSTRUCOES};
use crate::cursor;
use crate::sistema::{self, cofre};

const SERVICO_NO_COFRE: &str = "com.sharkisland.app.gemini";
const PAGINA_DA_CHAVE: &str = "https://aistudio.google.com/apikey";
const AVISO_ACEITO: &str = "aviso-do-gemini-aceito";
const LIMITE_DE_LETRAS: usize = 2000;
const TAMANHO_DE_CHAVE: std::ops::RangeInclusive<usize> = 20..=300;

#[derive(Default)]
pub struct Controle {
    /// Evita consultar as Chaves do macOS a cada pedido.
    chave: Mutex<Option<String>>,
    trabalhando: AtomicBool,
}

impl Controle {
    fn chave(&self) -> Result<Option<String>, Falha> {
        let mut guardada = self.chave.lock().unwrap_or_else(|e| e.into_inner());
        if guardada.is_none() {
            *guardada = cofre::ler(SERVICO_NO_COFRE).map_err(|_| Falha::CofreFechado)?;
        }
        Ok(guardada.clone())
    }

    fn lembrar(&self, chave: Option<String>) {
        *self.chave.lock().unwrap_or_else(|e| e.into_inner()) = chave;
    }
}

/// O que ainda falta para o primeiro pedido.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preparo {
    aviso_aceito: bool,
    tem_chave: bool,
    tem_permissao: bool,
}

#[tauri::command]
pub fn aviso_aceito(app: AppHandle) -> bool {
    marca_do_aviso(&app).is_some_and(|marca| marca.exists())
}

#[tauri::command]
pub fn aceitar_aviso(app: AppHandle) -> Result<(), String> {
    let marca = marca_do_aviso(&app).ok_or("sem pasta do app")?;
    marca
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&marca, ""))
        .map_err(|erro| erro.to_string())
}

fn marca_do_aviso(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|pasta| pasta.join(AVISO_ACEITO))
}

/// `async` porque o macOS pode parar para perguntar sobre as Chaves.
#[tauri::command(async)]
pub fn ver_preparo(app: AppHandle, controle: State<Controle>) -> Result<Preparo, Falha> {
    let aviso_aceito = aviso_aceito(app);
    Ok(Preparo {
        aviso_aceito,
        tem_chave: aviso_aceito && controle.chave()?.is_some(),
        tem_permissao: sistema::tem_permissao(),
    })
}

/// Só guarda uma chave que o Google aceitou.
#[tauri::command(async)]
pub fn guardar_chave(chave: String, controle: State<Controle>) -> Result<(), Falha> {
    let chave = chave.trim().to_owned();
    if !TAMANHO_DE_CHAVE.contains(&chave.len()) || !chave.chars().all(|c| c.is_ascii_graphic()) {
        return Err(Falha::ChaveRecusada);
    }
    gemini::conferir_chave(&chave)?;
    cofre::guardar(SERVICO_NO_COFRE, &chave).map_err(|_| Falha::CofreFechado)?;
    controle.lembrar(Some(chave));
    Ok(())
}

#[tauri::command(async)]
pub fn apagar_chave(controle: State<Controle>) -> Result<(), Falha> {
    cofre::apagar(SERVICO_NO_COFRE).map_err(|_| Falha::CofreFechado)?;
    controle.lembrar(None);
    Ok(())
}

#[tauri::command]
pub fn abrir_pagina_da_chave() {
    sistema::abrir_pagina(PAGINA_DA_CHAVE);
}

#[tauri::command]
pub fn pedir_permissao() {
    sistema::pedir_permissao();
}

/// Faz o pedido inteiro e devolve como terminou. O texto nunca vai para o log.
#[tauri::command(async)]
pub fn controlar_pc(
    app: AppHandle,
    pedido: String,
    controle: State<Controle>,
) -> Result<Desfecho, Falha> {
    let pedido = pedido.trim().to_owned();
    if pedido.is_empty() || pedido.chars().count() > LIMITE_DE_LETRAS {
        return Err(Falha::PedidoInvalido);
    }
    if !aviso_aceito(app.clone()) {
        return Err(Falha::AvisoPendente);
    }
    let chave = controle.chave()?.ok_or(Falha::SemChave)?;
    if !sistema::tem_permissao() {
        return Err(Falha::SemPermissao);
    }
    let _vez = Vez::pegar(&controle.trabalhando).ok_or(Falha::JaTrabalhando)?;
    let mut motor = Gemini::novo(chave, INSTRUCOES, &agente::declaracoes());
    let apontar = |alvo| cursor::apontar(&app, alvo);
    let desfecho = agente::executar(pedido, &mut motor, &sistema::Atual, &apontar);
    cursor::encerrar(&app);
    desfecho
}

/// Um pedido por vez. Devolve a vez sozinha, mesmo se algo falhar no meio.
struct Vez<'a>(&'a AtomicBool);

impl<'a> Vez<'a> {
    fn pegar(ocupado: &'a AtomicBool) -> Option<Self> {
        (!ocupado.swap(true, Ordering::AcqRel)).then_some(Self(ocupado))
    }
}

impl Drop for Vez<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_um_pedido_por_vez() {
        let ocupado = AtomicBool::new(false);
        let vez = Vez::pegar(&ocupado);
        assert!(vez.is_some());
        assert!(Vez::pegar(&ocupado).is_none());
        drop(vez);
        assert!(Vez::pegar(&ocupado).is_some());
    }
}
