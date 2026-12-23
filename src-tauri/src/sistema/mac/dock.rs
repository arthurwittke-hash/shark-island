//! Onde está o ícone de um app no Dock.

use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;

use super::elemento::Nativo;
use crate::sistema::{Instalado, Ponto};

const IDENTIFICADOR: &str = "com.apple.dock";

/// `None` se o app não estiver no Dock.
pub fn icone(app: &Instalado) -> Option<Ponto> {
    let identificador = NSString::from_str(IDENTIFICADOR);
    let dock = NSRunningApplication::runningApplicationsWithBundleIdentifier(&identificador)
        .firstObject()?;
    Nativo::do_app(dock.processIdentifier())
        .filhos()
        .iter()
        .flat_map(Nativo::filhos)
        .find(|item| {
            item.texto("AXSubrole").as_deref() == Some("AXApplicationDockItem")
                && item.texto("AXTitle").as_deref() == Some(app.nome.as_str())
        })?
        .centro()
}
