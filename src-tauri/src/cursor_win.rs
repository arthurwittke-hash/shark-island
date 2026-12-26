//! O cursor do tubarão: um desenho numa janela transparente sobre a tela toda.
//! O mouse de verdade não se mexe, e os cliques atravessam a janela.

use tauri::{AppHandle, Emitter, Manager, Monitor, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowPos, ShowWindow, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
};

use crate::freio::Freio;
use crate::nativo;
use crate::passeio::{Passeio, Ponto, ABAIXO_DA_PILULA, CHEGADA, PAGINA, ROTULO, TITULO};
use crate::sistema;

/// Uma janela do tamanho exato da tela faria o Windows achar que é um jogo em tela cheia.
const SOBRA_EMBAIXO: i32 = 1;
const ALTURA_DA_PILULA: f64 = 32.0;

/// Uma tela, na medida do Windows. A escala converte para a medida da página.
#[derive(Clone, Copy, Debug)]
struct Tela {
    x: i32,
    y: i32,
    largura: i32,
    altura: i32,
    escala: f64,
}

impl From<&Monitor> for Tela {
    fn from(monitor: &Monitor) -> Self {
        Self {
            x: monitor.position().x,
            y: monitor.position().y,
            largura: monitor.size().width as i32,
            altura: monitor.size().height as i32,
            escala: monitor.scale_factor(),
        }
    }
}

impl Tela {
    /// Onde o ponto fica dentro desta tela. `None` se estiver fora dela.
    fn localizar(&self, ponto: sistema::Ponto) -> Option<Ponto> {
        let (x, y) = (ponto.x - f64::from(self.x), ponto.y - f64::from(self.y));
        let cabe = (0.0..f64::from(self.largura)).contains(&x)
            && (0.0..f64::from(self.altura)).contains(&y);
        cabe.then_some(Ponto {
            x: x / self.escala,
            y: y / self.escala,
        })
    }

    fn em_pontos(&self) -> (f64, f64) {
        (
            f64::from(self.largura) / self.escala,
            f64::from(self.altura) / self.escala,
        )
    }
}

/// A janela nasce escondida e só aparece durante um passeio.
pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    let janela = WebviewWindowBuilder::new(app, ROTULO, WebviewUrl::App(PAGINA.into()))
        .title(TITULO)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .focused(false)
        .focusable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;
    janela.set_ignore_cursor_events(true)
}

/// Passeia por três pontos da tela, sem tocar em nada.
pub fn demonstrar(app: &AppHandle) {
    na_thread_principal(app, |app| {
        let Some(tela) = principal(app) else { return };
        let (largura, altura) = tela.em_pontos();
        let passeio = Passeio::de_demonstracao(casa(app, &tela), largura, altura);
        passear(app, &tela, passeio);
    });
}

/// Leva o cursor até o alvo e espera. Sem posição, ele fica perto da pílula.
pub fn apontar(app: &AppHandle, alvo: Option<sistema::Ponto>, freio: &Freio) {
    let posicao = if alvo.is_some() {
        "conhecida"
    } else {
        "desconhecida"
    };
    log::debug!("cursor: posição {posicao}");
    mover(app, alvo, false);
    freio.dormir(CHEGADA);
}

/// Fim do pedido: volta para a pílula e desaparece.
pub fn encerrar(app: &AppHandle) {
    mover(app, None, true);
}

fn mover(app: &AppHandle, alvo: Option<sistema::Ponto>, fim: bool) {
    na_thread_principal(app, move |app| {
        let Some(da_pilula) = principal(app) else {
            return;
        };
        // A janela vai para a tela onde está o alvo.
        let no_alvo = alvo.and_then(|ponto| {
            let telas = app.available_monitors().ok()?;
            telas.iter().map(Tela::from).find_map(|tela| {
                let local = tela.localizar(ponto)?;
                Some((tela, local))
            })
        });
        let (tela, alvos) = match no_alvo {
            Some((tela, ponto)) => (tela, vec![ponto]),
            None => (da_pilula, Vec::new()),
        };
        let casa = casa(app, &tela);
        passear(app, &tela, Passeio { casa, alvos, fim });
    });
}

fn na_thread_principal(app: &AppHandle, tarefa: impl FnOnce(&AppHandle) + Send + 'static) {
    let alvo = app.clone();
    let _ = app.run_on_main_thread(move || tarefa(&alvo));
}

fn principal(app: &AppHandle) -> Option<Tela> {
    let monitor = app.primary_monitor().ok().flatten()?;
    Some(Tela::from(&monitor))
}

/// No alto e no meio da tela do passeio. Na tela principal, é logo abaixo da pílula.
fn casa(app: &AppHandle, tela: &Tela) -> Ponto {
    let topo = nativo::medidas(app).map_or(0.0, |medidas| medidas.margem_topo);
    Ponto {
        x: tela.em_pontos().0 / 2.0,
        y: topo + ALTURA_DA_PILULA + ABAIXO_DA_PILULA,
    }
}

/// Precisa rodar na thread principal.
fn passear(app: &AppHandle, tela: &Tela, passeio: Passeio) {
    let Some(janela) = janela(app) else { return };
    let (x, y) = (tela.x, tela.y);
    let (largura, altura) = (tela.largura, tela.altura - SOBRA_EMBAIXO);
    let frente = Some(HWND_TOPMOST);
    let mostrar = SWP_NOACTIVATE | SWP_SHOWWINDOW;
    unsafe {
        // Primeiro o lugar: ao mudar de tela, a escala muda e o Windows refaz o tamanho.
        let _ = SetWindowPos(janela, frente, x, y, 0, 0, SWP_NOACTIVATE | SWP_NOSIZE);
        let _ = SetWindowPos(janela, frente, x, y, largura, altura, mostrar);
    }
    log::info!("cursor em passeio");
    let _ = app.emit_to(ROTULO, "passeio", passeio);
}

fn janela(app: &AppHandle) -> Option<HWND> {
    app.get_webview_window(ROTULO)?.hwnd().ok()
}

#[tauri::command]
pub fn recolher_cursor(app: AppHandle) {
    na_thread_principal(&app, |app| {
        if let Some(janela) = janela(app) {
            let _ = unsafe { ShowWindow(janela, SW_HIDE) };
            log::info!("cursor recolhido");
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn converte_para_a_tela_certa() {
        let principal = Tela {
            x: 0,
            y: 0,
            largura: 1920,
            altura: 1080,
            escala: 1.25,
        };
        // Um monitor à esquerda, com o topo acima do principal e sem ampliação.
        let externo = Tela {
            x: -1280,
            y: -100,
            largura: 1280,
            altura: 1024,
            escala: 1.0,
        };
        let ponto = |x, y| sistema::Ponto { x, y };
        let local = |tela: Tela, x, y| tela.localizar(ponto(x, y)).map(|p| (p.x, p.y));
        assert_eq!(local(principal, 100.0, 50.0), Some((80.0, 40.0)));
        assert_eq!(local(externo, -1000.0, 0.0), Some((280.0, 100.0)));
        assert_eq!(local(externo, 100.0, 50.0), None);
        assert_eq!(local(principal, -1.0, 50.0), None);
        assert_eq!(local(principal, 1920.0, 50.0), None);
    }
}
