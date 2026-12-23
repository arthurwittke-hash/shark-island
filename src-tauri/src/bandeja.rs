//! Ícone na barra de menus: Mostrar, Pausar e Sair.

use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Wry};

use crate::acompanhamento;
use crate::energia;
use crate::painel;

const MOSTRAR: &str = "mostrar";
const PAUSAR: &str = "pausar";
const SAIR: &str = "sair";
const ICONE: &[u8] = include_bytes!("../icons/bandeja.png");

pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let mostrar = MenuItem::with_id(app, MOSTRAR, "Mostrar", true, None::<&str>)?;
    let pausar = MenuItem::with_id(app, PAUSAR, "Pausar", true, None::<&str>)?;
    let separador = PredefinedMenuItem::separator(app)?;
    let sair = MenuItem::with_id(app, SAIR, "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&mostrar, &pausar, &separador, &sair])?;

    TrayIconBuilder::with_id("bandeja")
        .icon_templated(Image::from_bytes(ICONE)?)
        .tooltip("Shark Island")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, evento| match evento.id().as_ref() {
            MOSTRAR => {
                pausar_ou_continuar(app, &pausar, false);
                exibir(app);
            }
            PAUSAR => pausar_ou_continuar(app, &pausar, !energia::esta_pausado(app)),
            SAIR => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

pub fn exibir(app: &AppHandle) {
    if let Some(painel) = painel::obter(app) {
        painel.order_front_regardless();
    }
    let _ = app.emit("mostrar", ());
}

fn pausar_ou_continuar(app: &AppHandle, item: &MenuItem<Wry>, pausado: bool) {
    if pausado {
        acompanhamento::parar(app);
    }
    energia::pausar(app, pausado);
    let _ = item.set_text(if pausado { "Continuar" } else { "Pausar" });
}
