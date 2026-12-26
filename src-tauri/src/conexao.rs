//! Endereço e token da pílula, guardados fora do repositório.
//!
//! O arquivo já sai no formato de configuração do curl. Assim o hook não
//! precisa pôr o token na linha de comando, onde outros processos o veriam.

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const BYTES_DO_TOKEN: usize = 32;
const NOME_DO_ARQUIVO: &str = "conexao.curl";
pub const CABECALHO: &str = "X-Shark-Token";
pub const CAMINHO: &str = "/evento";
/// Abre a pílula, como o clique. Usado pela demonstração.
pub const CAMINHO_ABRIR: &str = "/abrir";
/// Dispara a demonstração do cursor.
pub const CAMINHO_CURSOR: &str = "/cursor";
/// Dispara o ensaio do Sim/Não.
pub const CAMINHO_PERGUNTA: &str = "/pergunta";
/// Dispara o ensaio do formulário de teste.
pub const CAMINHO_PREENCHER: &str = "/preencher";
/// A página do formulário de teste. É a única rota sem token: o navegador não tem como mandá-lo.
pub const CAMINHO_FORMULARIO: &str = "/formulario";

pub struct Token(String);

impl Token {
    pub fn novo() -> io::Result<Self> {
        let mut bytes = [0_u8; BYTES_DO_TOKEN];
        getrandom::fill(&mut bytes).map_err(|erro| io::Error::other(erro.to_string()))?;
        Ok(Self(
            bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
        ))
    }

    /// Compara sempre todos os bytes, para o tempo de resposta não dar pistas.
    pub fn confere(&self, recebido: &str) -> bool {
        let (certo, recebido) = (self.0.as_bytes(), recebido.as_bytes());
        certo.len() == recebido.len()
            && certo
                .iter()
                .zip(recebido)
                .fold(0, |diferenca, (a, b)| diferenca | (a ^ b))
                == 0
    }
}

pub fn arquivo_em(pasta: &Path) -> PathBuf {
    pasta.join(NOME_DO_ARQUIVO)
}

pub fn gravar(pasta: &Path, porta: u16, token: &Token) -> io::Result<()> {
    let (mut criar_pasta, mut abrir) = (DirBuilder::new(), OpenOptions::new());
    so_para_o_dono(&mut criar_pasta, &mut abrir);
    criar_pasta.recursive(true).create(pasta)?;
    let provisorio = pasta.join(format!("{NOME_DO_ARQUIVO}.novo"));
    let _ = fs::remove_file(&provisorio);
    let mut arquivo = abrir.write(true).create_new(true).open(&provisorio)?;
    write!(
        arquivo,
        "url = \"http://127.0.0.1:{porta}{CAMINHO}\"\nheader = \"{CABECALHO}: {}\"\n",
        token.0
    )?;
    fs::rename(provisorio, arquivo_em(pasta))
}

#[cfg(unix)]
fn so_para_o_dono(pasta: &mut DirBuilder, arquivo: &mut OpenOptions) {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    pasta.mode(0o700);
    arquivo.mode(0o600);
}

/// No Windows, a pasta AppData já nasce fechada para as outras contas do computador.
#[cfg(windows)]
fn so_para_o_dono(_: &mut DirBuilder, _: &mut OpenOptions) {}

/// Apaga o arquivo só se ele ainda for desta execução do app.
pub fn apagar(pasta: &Path, token: &Token) {
    let arquivo = arquivo_em(pasta);
    if fs::read_to_string(&arquivo).is_ok_and(|texto| texto.contains(&token.0)) {
        let _ = fs::remove_file(arquivo);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_de_teste(nome: &str) -> PathBuf {
        std::env::temp_dir().join(format!("shark-island-{nome}-{}", std::process::id()))
    }

    #[test]
    fn cada_token_e_longo_e_unico() {
        let (a, b) = (Token::novo().unwrap(), Token::novo().unwrap());
        assert_eq!(a.0.len(), BYTES_DO_TOKEN * 2);
        assert_ne!(a.0, b.0);
    }

    #[test]
    fn so_aceita_o_token_exato() {
        let token = Token::novo().unwrap();
        assert!(token.confere(&token.0.clone()));
        assert!(!token.confere(""));
        assert!(!token.confere(&token.0[1..]));
        assert!(!token.confere(&token.0.to_uppercase().replace('A', "B")));
    }

    #[test]
    fn grava_so_para_o_dono_e_apaga_ao_sair() {
        let pasta = pasta_de_teste("conexao");
        let token = Token::novo().unwrap();
        gravar(&pasta, 4321, &token).unwrap();

        let arquivo = arquivo_em(&pasta);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let modo = fs::metadata(&arquivo).unwrap().permissions().mode() & 0o777;
            assert_eq!(modo, 0o600);
        }
        assert!(fs::read_to_string(&arquivo)
            .unwrap()
            .contains("127.0.0.1:4321/evento"));

        apagar(&pasta, &Token::novo().unwrap());
        assert!(arquivo.exists(), "não apaga a conexão de outra execução");
        apagar(&pasta, &token);
        assert!(!arquivo.exists());
        let _ = fs::remove_dir_all(pasta);
    }
}
