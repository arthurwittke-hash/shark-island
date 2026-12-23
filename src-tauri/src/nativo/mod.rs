//! O que a pílula precisa do sistema operacional: a janela no topo da tela, o mouse
//! e os avisos de tela bloqueada ou apagada. Cada sistema tem a sua pasta.

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(windows)]
mod win;
#[cfg(windows)]
pub use win::*;

/// Onde o mouse está em relação à janela da pílula, em pontos.
#[derive(Clone, Copy, Debug)]
pub struct NoPalco {
    pub do_centro: f64,
    /// Para baixo, a partir do topo.
    pub do_topo: f64,
}
