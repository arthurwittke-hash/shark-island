//! Servidor local que recebe os hooks. Só escuta em 127.0.0.1 e exige o token.

use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Method, Request, Response, Server};

use crate::bandeja;
use crate::conexao::{self, Token};
use crate::energia;
use crate::tradutor::{Novidade, Tradutor};

/// Hooks de escrita trazem o arquivo inteiro. Acima disso, o evento é ignorado.
const TAMANHO_MAXIMO: u64 = 16 * 1024 * 1024;

const FORMULARIO: &str = include_str!("formulario.html");

/// O endereço do formulário de teste nesta execução.
#[cfg(target_os = "macos")]
pub struct Formulario(pub String);

/// Vazio quando o servidor local não subiu: aí o Safari fica todo bloqueado.
#[cfg(target_os = "macos")]
pub fn formulario(app: &AppHandle) -> String {
    let guardado = app.try_state::<Formulario>();
    guardado.map_or_else(String::new, |f| f.0.clone())
}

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
    #[cfg(target_os = "macos")]
    app.manage(Formulario(format!(
        "http://127.0.0.1:{porta}{}",
        conexao::CAMINHO_FORMULARIO
    )));
    app.manage(Conexao {
        pasta,
        token: token.clone(),
    });

    let app = app.clone();
    std::thread::spawn(move || {
        atender(&servidor, &token, |recado| match recado {
            Recado::Novidade(novidade) => {
                let _ = app.emit("novidade", novidade);
            }
            // Quem pausou não quer ver a pílula abrir sozinha.
            Recado::Abrir | Recado::Cursor | Recado::Ensaio(_) if energia::esta_pausado(&app) => {}
            Recado::Ensaio(qual) => ensaiar(&app, qual),
            Recado::Cursor => mostrar_cursor(&app),
            Recado::Abrir => {
                let alvo = app.clone();
                let _ = app.run_on_main_thread(move || bandeja::exibir(&alvo));
            }
        });
    });
    Ok(())
}

#[cfg(target_os = "macos")]
fn ensaiar(app: &AppHandle, qual: &str) {
    // O ensaio não atravessa um pedido de verdade.
    if !app.state::<crate::acompanhamento::EmCurso>().ocupado() {
        let _ = app.emit_to(crate::painel::ROTULO, "ensaio", qual);
    }
}

#[cfg(target_os = "macos")]
fn mostrar_cursor(app: &AppHandle) {
    crate::cursor::demonstrar(app);
}

#[cfg(windows)]
fn ensaiar(_: &AppHandle, _: &str) {
    log::warn!("o Controlar PC ainda não existe no Windows");
}

#[cfg(windows)]
fn mostrar_cursor(app: &AppHandle) {
    ensaiar(app, "cursor");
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

enum Recado {
    Novidade(Novidade),
    Abrir,
    Cursor,
    /// "pergunta" ou "formulario".
    Ensaio(&'static str),
}

fn atender(servidor: &Server, token: &Token, mut entregar: impl FnMut(Recado)) {
    let mut tradutor = Tradutor::default();
    for mut requisicao in servidor.incoming_requests() {
        if requisicao.method() == &Method::Get && requisicao.url() == conexao::CAMINHO_FORMULARIO {
            let _ = requisicao.respond(pagina_do_formulario());
            continue;
        }
        if !autorizada(&requisicao, token) {
            let _ = requisicao.respond(Response::empty(401));
            continue;
        }
        let resposta = match receber(&mut requisicao) {
            Ok(corpo) => {
                let recado = if requisicao.url() == conexao::CAMINHO_ABRIR {
                    Some(Recado::Abrir)
                } else if requisicao.url() == conexao::CAMINHO_CURSOR {
                    Some(Recado::Cursor)
                } else if requisicao.url() == conexao::CAMINHO_PERGUNTA {
                    Some(Recado::Ensaio("pergunta"))
                } else if requisicao.url() == conexao::CAMINHO_PREENCHER {
                    Some(Recado::Ensaio("formulario"))
                } else {
                    tradutor.traduzir(&corpo).map(Recado::Novidade)
                };
                recado.into_iter().for_each(&mut entregar);
                204
            }
            Err(codigo) => codigo,
        };
        let _ = requisicao.respond(Response::empty(resposta));
    }
}

fn pagina_do_formulario() -> Response<std::io::Cursor<Vec<u8>>> {
    let tipo = tiny_http::Header::from_bytes("Content-Type", "text/html; charset=utf-8")
        .expect("cabeçalho fixo");
    Response::from_string(FORMULARIO).with_header(tipo)
}

fn autorizada(requisicao: &Request, token: &Token) -> bool {
    requisicao
        .headers()
        .iter()
        .find(|cabecalho| cabecalho.field.equiv(conexao::CABECALHO))
        .is_some_and(|cabecalho| token.confere(cabecalho.value.as_str()))
}

/// Devolve o corpo do evento ou o código HTTP da recusa.
fn receber(requisicao: &mut Request) -> Result<Vec<u8>, u16> {
    let caminhos = [
        conexao::CAMINHO,
        conexao::CAMINHO_ABRIR,
        conexao::CAMINHO_CURSOR,
        conexao::CAMINHO_PERGUNTA,
        conexao::CAMINHO_PREENCHER,
    ];
    let conhecido = caminhos.contains(&requisicao.url());
    if requisicao.method() != &Method::Post || !conhecido {
        return Err(404);
    }
    let mut corpo = Vec::new();
    requisicao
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

    fn enviar(porta: u16, caminho: &str, cabecalho: &str) -> String {
        let mut conexao = TcpStream::connect((Ipv4Addr::LOCALHOST, porta)).unwrap();
        write!(
            conexao,
            "POST {caminho} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n{cabecalho}Content-Length: {}\r\n\r\n{EVENTO}",
            EVENTO.len()
        )
        .unwrap();
        let mut resposta = String::new();
        conexao.read_to_string(&mut resposta).unwrap();
        resposta
    }

    fn pegar(porta: u16, caminho: &str) -> String {
        let mut conexao = TcpStream::connect((Ipv4Addr::LOCALHOST, porta)).unwrap();
        write!(
            conexao,
            "GET {caminho} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n"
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

        assert!(enviar(porta, "/evento", "").starts_with("HTTP/1.1 401"));
        assert!(enviar(porta, "/evento", "X-Shark-Token: errado\r\n").starts_with("HTTP/1.1 401"));
        assert!(enviar(porta, "/abrir", "").starts_with("HTTP/1.1 401"));
        assert!(recebe.recv_timeout(Duration::from_millis(50)).is_err());

        let texto = std::fs::read_to_string(conexao::arquivo_em(&pasta)).unwrap();
        let certo = texto.split('"').find(|t| t.starts_with("X-Shark")).unwrap();
        let certo = format!("{certo}\r\n");
        let entregue = || recebe.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(enviar(porta, "/evento", &certo).starts_with("HTTP/1.1 204"));
        assert!(matches!(entregue(), Recado::Novidade(_)));
        assert!(enviar(porta, "/abrir", &certo).starts_with("HTTP/1.1 204"));
        assert!(matches!(entregue(), Recado::Abrir));
        assert!(enviar(porta, "/cursor", &certo).starts_with("HTTP/1.1 204"));
        assert!(matches!(entregue(), Recado::Cursor));
        assert!(enviar(porta, "/pergunta", "").starts_with("HTTP/1.1 401"));
        assert!(enviar(porta, "/pergunta", &certo).starts_with("HTTP/1.1 204"));
        assert!(matches!(entregue(), Recado::Ensaio("pergunta")));
        assert!(enviar(porta, "/preencher", &certo).starts_with("HTTP/1.1 204"));
        assert!(matches!(entregue(), Recado::Ensaio("formulario")));
        assert!(enviar(porta, "/outro", &certo).starts_with("HTTP/1.1 404"));
        assert!(
            enviar(porta, "/formulario", "").starts_with("HTTP/1.1 401"),
            "só GET"
        );
        assert!(pegar(porta, "/formulario").contains("Formulário de teste"));
        assert!(recebe.recv_timeout(Duration::from_millis(50)).is_err());
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn escuta_somente_nesta_maquina() {
        let (servidor, _) = escutar().unwrap();
        assert!(servidor.server_addr().to_ip().unwrap().ip().is_loopback());
    }
}
