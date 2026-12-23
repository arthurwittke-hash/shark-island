//! A pílula no macOS.

mod avisos;
pub mod painel;
pub mod tela;

pub use avisos::{vigiar_energia, vigiar_mouse};
pub use painel::{
    aceitar_mouse, criar_painel, medidas, mostrar_painel, mouse_no_palco, posicionar, vigiar_telas,
};
