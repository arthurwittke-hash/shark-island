//! Servidor local que recebe os hooks. Só escuta em 127.0.0.1 e exige o token.

use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Method, Request, Response, Server};

use crate::conexao::{self, Token};
use crate::tradutor::{Novidade, Tradutor};

/// Hooks de escrita trazem o arquivo inteiro. Acima disso, o evento é ignorado.
const TAMANHO_MAXIMO: u64 = 16 * 1024 * 1024;

type Erro = Box<dyn std::error::Error>;

/// O que precisa ser desfeito quando o app fecha.
pub struct Conexao {
    pasta: PathBuf,
    token: Arc<Token>,
}

impl Conexao {
    pub fn encerrar(&self) {
        conexao::apagar(&self.pasta, &self.token);
    }
}

pub fn iniciar(app: &AppHandle) -> Result<(), Erro> {
    let pasta = app.path().app_data_dir()?;
    let token = Arc::new(Token::novo()?);
    let (servidor, porta) = escutar()?;
    conexao::gravar(&pasta, porta, &token)?;
    app.manage(Conexao {
        pasta,
        token: token.clone(),
    });

    let app = app.clone();
    std::thread::spawn(move || {
        atender(&servidor, &token, |novidade| {
            let _ = app.emit("novidade", novidade);
        });
    });
    Ok(())
}

/// O sistema escolhe uma porta livre a cada abertura.
fn escutar() -> Result<(Server, u16), Erro> {
    let endereco = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let servidor = Server::http(endereco).map_err(std::io::Error::other)?;
    let porta = servidor
        .server_addr()
        .to_ip()
        .ok_or("o servidor local ficou sem porta")?
        .port();
    Ok((servidor, porta))
}

fn atender(servidor: &Server, token: &Token, mut entregar: impl FnMut(Novidade)) {
    let mut tradutor = Tradutor::default();
    for mut pedido in servidor.incoming_requests() {
        let resposta = match receber(&mut pedido, token) {
            Ok(corpo) => {
                if let Some(novidade) = tradutor.traduzir(&corpo) {
                    entregar(novidade);
                }
                204
            }
            Err(codigo) => codigo,
        };
        let _ = pedido.respond(Response::empty(resposta));
    }
}

/// Devolve o corpo do pedido ou o código HTTP da recusa.
fn receber(pedido: &mut Request, token: &Token) -> Result<Vec<u8>, u16> {
    let autorizado = pedido
        .headers()
        .iter()
        .find(|cabecalho| cabecalho.field.equiv(conexao::CABECALHO))
        .is_some_and(|cabecalho| token.confere(cabecalho.value.as_str()));
    if !autorizado {
        return Err(401);
    }
    if pedido.method() != &Method::Post || pedido.url() != conexao::CAMINHO {
        return Err(404);
    }
    let mut corpo = Vec::new();
    pedido
        .as_reader()
        .take(TAMANHO_MAXIMO + 1)
        .read_to_end(&mut corpo)
        .map_err(|_| 400_u16)?;
    if corpo.len() as u64 > TAMANHO_MAXIMO {
        return Err(413);
    }
    Ok(corpo)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::net::TcpStream;
    use std::sync::mpsc;
    use std::time::Duration;

    const EVENTO: &str = r#"{"hook_event_name":"Stop","session_id":"a"}"#;

    fn enviar(porta: u16, cabecalho: &str) -> String {
        let mut conexao = TcpStream::connect((Ipv4Addr::LOCALHOST, porta)).unwrap();
        write!(
            conexao,
            "POST /evento HTTP/1.1\r\nHost: x\r\nConnection: close\r\n{cabecalho}Content-Length: {}\r\n\r\n{EVENTO}",
            EVENTO.len()
        )
        .unwrap();
        let mut resposta = String::new();
        conexao.read_to_string(&mut resposta).unwrap();
        resposta
    }

    #[test]
    fn recusa_sem_token_e_entrega_com_token() {
        let pasta = std::env::temp_dir().join(format!("shark-servidor-{}", std::process::id()));
        let token = Arc::new(Token::novo().unwrap());
        let (servidor, porta) = escutar().unwrap();
        conexao::gravar(&pasta, porta, &token).unwrap();
        let (envia, recebe) = mpsc::channel();
        std::thread::spawn(move || atender(&servidor, &token, |n| envia.send(n).unwrap()));

        assert!(enviar(porta, "").starts_with("HTTP/1.1 401"));
        assert!(enviar(porta, "X-Shark-Token: errado\r\n").starts_with("HTTP/1.1 401"));
        assert!(recebe.recv_timeout(Duration::from_millis(50)).is_err());

        let texto = std::fs::read_to_string(conexao::arquivo_em(&pasta)).unwrap();
        let certo = texto.split('"').find(|t| t.starts_with("X-Shark")).unwrap();
        assert!(enviar(porta, &format!("{certo}\r\n")).starts_with("HTTP/1.1 204"));
        assert!(recebe.recv_timeout(Duration::from_secs(1)).is_ok());
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn escuta_somente_nesta_maquina() {
        let (servidor, _) = escutar().unwrap();
        assert!(servidor.server_addr().to_ip().unwrap().ip().is_loopback());
    }
}
