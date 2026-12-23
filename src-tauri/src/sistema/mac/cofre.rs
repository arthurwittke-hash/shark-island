//! A chave do motor, guardada nas Chaves do macOS (Keychain).

use security_framework::passwords::{
    delete_generic_password, get_generic_password, set_generic_password,
};

const CONTA: &str = "chave-da-api";
const NAO_ENCONTRADO: i32 = -25300;

/// O macOS negou ou a pessoa recusou o acesso às Chaves.
#[derive(Debug)]
pub struct Fechado;

pub fn ler(servico: &str) -> Result<Option<String>, Fechado> {
    match get_generic_password(servico, CONTA) {
        Ok(bytes) => String::from_utf8(bytes).map(Some).map_err(|_| Fechado),
        Err(erro) if erro.code() == NAO_ENCONTRADO => Ok(None),
        Err(_) => Err(Fechado),
    }
}

pub fn guardar(servico: &str, chave: &str) -> Result<(), Fechado> {
    set_generic_password(servico, CONTA, chave.as_bytes()).map_err(|_| Fechado)
}

pub fn apagar(servico: &str) -> Result<(), Fechado> {
    match delete_generic_password(servico, CONTA) {
        Err(erro) if erro.code() != NAO_ENCONTRADO => Err(Fechado),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    #[ignore = "cria e apaga um item de teste nas Chaves do Mac"]
    fn guarda_troca_le_e_apaga() {
        let servico = "com.sharkisland.teste";
        guardar(servico, "primeira").unwrap();
        guardar(servico, "segunda").unwrap();
        assert_eq!(ler(servico).unwrap().as_deref(), Some("segunda"));
        apagar(servico).unwrap();
        assert_eq!(ler(servico).unwrap(), None);
        apagar(servico).unwrap();
    }
}
