//! A pílula no Windows 10 e 11.

mod avisos;
pub mod painel;

use windows::core::w;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
use windows::Win32::System::Threading::CreateMutexW;

pub use avisos::{vigiar_energia, vigiar_mouse, vigiar_telas};
pub use painel::{
    aceitar_mouse, criar_painel, medidas, mostrar_painel, mouse_no_palco, posicionar,
};

/// O Windows deixa abrir o mesmo programa várias vezes. A segunda pílula não deve aparecer.
pub fn ja_esta_aberto() -> bool {
    // A marca some sozinha quando o app fecha, por isso ela não é liberada aqui.
    let marca = unsafe { CreateMutexW(None, false, w!("Local\\com.sharkisland.app")) };
    marca.is_ok() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS
}
