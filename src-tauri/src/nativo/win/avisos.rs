//! Avisos do Windows: tela bloqueada, apagada ou diferente, e mouse em movimento.

use std::time::Duration;

use tauri::AppHandle;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Power::{RegisterPowerSettingNotification, POWERBROADCAST_SETTING};
use windows::Win32::System::RemoteDesktop::{
    WTSRegisterSessionNotification, NOTIFY_FOR_THIS_SESSION,
};
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_WINDOW_HANDLE, PBT_POWERSETTINGCHANGE, SPI_SETWORKAREA, WM_DISPLAYCHANGE,
    WM_DPICHANGED, WM_POWERBROADCAST, WM_SETTINGCHANGE, WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK,
    WTS_SESSION_UNLOCK,
};

use super::painel;
use crate::energia::Tela;

const ENTRE_OLHADAS: Duration = Duration::from_millis(50);
const TELA_APAGADA: u8 = 0;

/// Cada vigia recebe as mensagens da janela da pílula por um número próprio.
const VIGIA_DA_ENERGIA: usize = 1;
const VIGIA_DAS_TELAS: usize = 2;

type Leitor = Box<dyn Fn(u32, WPARAM, LPARAM)>;

pub fn vigiar_energia(app: &AppHandle, avisar: fn(&AppHandle, Tela)) {
    let Some(janela) = janela(app) else { return };
    let app = app.clone();
    escutar(janela, VIGIA_DA_ENERGIA, move |mensagem, w, l| {
        if let Some(tela) = ler_tela(mensagem, w, l) {
            depois(&app, move |app| avisar(app, tela));
        }
    });
    let pedidos = unsafe {
        [
            WTSRegisterSessionNotification(janela, NOTIFY_FOR_THIS_SESSION),
            RegisterPowerSettingNotification(
                HANDLE(janela.0),
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            )
            .map(drop),
        ]
    };
    for erro in pedidos.into_iter().filter_map(Result::err) {
        log::error!("o Windows não vai avisar sobre a tela: {erro}");
    }
}

pub fn vigiar_telas(app: &AppHandle, ao_mudar: fn(&AppHandle)) {
    let Some(janela) = janela(app) else { return };
    let app = app.clone();
    escutar(janela, VIGIA_DAS_TELAS, move |mensagem, w, _| {
        let area_util = mensagem == WM_SETTINGCHANGE && w.0 == SPI_SETWORKAREA.0 as usize;
        if area_util || matches!(mensagem, WM_DISPLAYCHANGE | WM_DPICHANGED) {
            depois(&app, ao_mudar);
        }
    });
}

/// Olhar a posição custa menos que um gancho global, que atrasaria o mouse de todos os apps.
pub fn vigiar_mouse(app: &AppHandle, ao_mover: fn(&AppHandle)) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut antes = None;
        loop {
            std::thread::sleep(ENTRE_OLHADAS);
            let agora = painel::mouse();
            if agora == antes {
                continue;
            }
            antes = agora;
            let alvo = app.clone();
            if app.run_on_main_thread(move || ao_mover(&alvo)).is_err() {
                return;
            }
        }
    });
}

fn janela(app: &AppHandle) -> Option<HWND> {
    painel::obter(app)?.hwnd().ok()
}

fn ler_tela(mensagem: u32, w: WPARAM, l: LPARAM) -> Option<Tela> {
    match (mensagem, w.0 as u32) {
        (WM_WTSSESSION_CHANGE, WTS_SESSION_LOCK) => Some(Tela::Bloqueada(true)),
        (WM_WTSSESSION_CHANGE, WTS_SESSION_UNLOCK) => Some(Tela::Bloqueada(false)),
        (WM_POWERBROADCAST, PBT_POWERSETTINGCHANGE) => {
            // Seguro: nesta mensagem o Windows sempre entrega um POWERBROADCAST_SETTING.
            let ajuste = unsafe { (l.0 as *const POWERBROADCAST_SETTING).as_ref() }?;
            (ajuste.PowerSetting == GUID_CONSOLE_DISPLAY_STATE)
                .then(|| Tela::Apagada(ajuste.Data[0] == TELA_APAGADA))
        }
        _ => None,
    }
}

/// Passa a receber as mensagens da janela enquanto o app viver.
fn escutar(janela: HWND, vigia: usize, leitor: impl Fn(u32, WPARAM, LPARAM) + 'static) {
    let leitor: Leitor = Box::new(leitor);
    let dados = Box::into_raw(Box::new(leitor)) as usize;
    if !unsafe { SetWindowSubclass(janela, Some(repassar), vigia, dados) }.as_bool() {
        log::error!("o Windows não aceitou o vigia {vigia}");
    }
}

unsafe extern "system" fn repassar(
    janela: HWND,
    mensagem: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    dados: usize,
) -> LRESULT {
    // Seguro: `escutar` criou o leitor e nunca o libera.
    let leitor = unsafe { &*(dados as *const Leitor) };
    leitor(mensagem, w, l);
    unsafe { DefSubclassProc(janela, mensagem, w, l) }
}

/// A mensagem pode chegar no meio de outra operação da janela. Por isso a ação espera
/// a vez dela, em vez de rodar ali mesmo.
fn depois(app: &AppHandle, acao: impl FnOnce(&AppHandle) + Send + 'static) {
    let app = app.clone();
    std::thread::spawn(move || {
        let alvo = app.clone();
        let _ = app.run_on_main_thread(move || acao(&alvo));
    });
}
