//! O cursor do tubarão ainda não existe no Windows: as ações acontecem sem ele.

use tauri::AppHandle;

use crate::freio::Freio;
use crate::sistema::Ponto;

pub fn apontar(_: &AppHandle, _: Option<Ponto>, _: &Freio) {}

pub fn encerrar(_: &AppHandle) {}
