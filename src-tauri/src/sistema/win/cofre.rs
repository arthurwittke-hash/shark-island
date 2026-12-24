//! A chave do motor, guardada no Gerenciador de Credenciais do Windows.

use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CredDeleteW, CredFree, CredReadW, CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE,
    CRED_TYPE_GENERIC,
};

const CONTA: &str = "chave-da-api";

/// O Windows não deixou usar o Gerenciador de Credenciais.
#[derive(Debug)]
pub struct Fechado;

pub fn ler(servico: &str) -> Result<Option<String>, Fechado> {
    let mut achada: *mut CREDENTIALW = std::ptr::null_mut();
    let nome = HSTRING::from(servico);
    match unsafe { CredReadW(&nome, CRED_TYPE_GENERIC, None, &mut achada) } {
        Err(erro) if erro.code() == ERROR_NOT_FOUND.to_hresult() => return Ok(None),
        Err(_) => return Err(Fechado),
        Ok(()) => {}
    }
    // Seguro: o Windows entregou uma credencial válida, que só é liberada depois da cópia.
    let bytes = unsafe {
        let Some(credencial) = achada.as_ref() else {
            return Err(Fechado);
        };
        let tamanho = credencial.CredentialBlobSize as usize;
        let copia = if credencial.CredentialBlob.is_null() {
            Vec::new()
        } else {
            std::slice::from_raw_parts(credencial.CredentialBlob, tamanho).to_vec()
        };
        CredFree(achada.cast());
        copia
    };
    String::from_utf8(bytes).map(Some).map_err(|_| Fechado)
}

/// Fica só neste computador: não segue a conta para outros.
pub fn guardar(servico: &str, chave: &str) -> Result<(), Fechado> {
    let (nome, conta) = (HSTRING::from(servico), HSTRING::from(CONTA));
    let mut bytes = chave.as_bytes().to_vec();
    let credencial = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(nome.as_ptr().cast_mut()),
        UserName: PWSTR(conta.as_ptr().cast_mut()),
        CredentialBlobSize: bytes.len() as u32,
        CredentialBlob: bytes.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // Seguro: o Windows só lê estes ponteiros, e tudo vive até o fim da chamada.
    unsafe { CredWriteW(&credencial, 0) }.map_err(|_| Fechado)
}

pub fn apagar(servico: &str) -> Result<(), Fechado> {
    match unsafe { CredDeleteW(&HSTRING::from(servico), CRED_TYPE_GENERIC, None) } {
        Err(erro) if erro.code() != ERROR_NOT_FOUND.to_hresult() => Err(Fechado),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn guarda_troca_le_e_apaga() {
        let servico = format!("com.sharkisland.teste.{}", std::process::id());
        assert_eq!(ler(&servico).unwrap(), None);
        guardar(&servico, "primeira").unwrap();
        guardar(&servico, "segunda").unwrap();
        assert_eq!(ler(&servico).unwrap().as_deref(), Some("segunda"));
        apagar(&servico).unwrap();
        assert_eq!(ler(&servico).unwrap(), None);
        apagar(&servico).unwrap();
    }
}
