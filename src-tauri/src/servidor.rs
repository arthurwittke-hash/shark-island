//! Servidor local que recebe os hooks. Só escuta em 127.0.0.1 e exige o token.

use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;

use tauri::{AppHandle, Emitter, Manager};
use tiny_http::{Method, Request, Response, Server};

use crate::acompanhamento::EmCurso;
use crate::bandeja;
use crate::conexao::{self, Token};
use crate::energia;
use crate::painel;
use crate::pedidos::{Entrega, Pedidos};
use crate::tradutor::{Novidade, Tradutor};

/// Hooks de escrita trazem o arquivo inteiro. Acima disso, o evento é ignorado.
const TAMANHO_MAXIMO: u64 = 16 * 1024 * 1024;

const FORMULARIO: &str = include_str!("formulario.html");

/// O endereço do formulário de teste nesta execução.
pub struct Formulario(pub String);

/// Vazio quando o servidor local não subiu: aí o Safari fica todo bloqueado.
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
            Recado::Busca(busca) => {
                let app = app.clone();
                std::thread::spawn(move || busca.responder(&app.state::<Pedidos>()));
            }
            // Quem pausou não quer ver a pílula abrir sozinha.
            Recado::Abrir | Recado::Cursor | Recado::Ensaio(_) if energia::esta_pausado(&app) => {}
            // O ensaio não atravessa um pedido de verdade.
            Recado::Ensaio(_) if app.state::<EmCurso>().ocupado() => {}
            Recado::Ensaio(qual) => {
                let _ = app.emit_to(painel::ROTULO, "ensaio", qual);
            }
            Recado::Cursor => crate::cursor::demonstrar(&app),
            Recado::Abrir => {
                let alvo = app.clone();
                let _ = app.run_on_main_thread(move || bandeja::exibir(&alvo));
            }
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

enum Recado {
    Novidade(Novidade),
    Abrir,
    Cursor,
    /// "pergunta" ou "formulario".
    Ensaio(&'static str),
    Busca(Busca),
}

/// O canal da sessão à espera de um pedido.
struct Busca {
    requisicao: Request,
    recebido: u64,
}

impl Busca {
    /// Demora até haver um pedido, por isso roda fora da fila dos hooks.
    fn responder(self, pedidos: &Pedidos) {
        let _ = match pedidos.buscar(self.recebido) {
            Entrega::Pedido(pedido) => {
                let corpo = serde_json::to_string(&pedido).unwrap_or_default();
                self.requisicao.respond(Response::from_string(corpo))
            }
            Entrega::Nada => self.requisicao.respond(Response::empty(204)),
            Entrega::OutraSessaoAssumiu => self.requisicao.respond(Response::empty(409)),
        };
    }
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
        if let Some(recebido) = busca_de_pedido(&requisicao) {
            entregar(Recado::Busca(Busca {
                requisicao,
                recebido,
            }));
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

/// `GET /pedidos?recebido=3` devolve 3: o último pedido que o canal já recebeu.
fn busca_de_pedido(requisicao: &Request) -> Option<u64> {
    let consulta = requisicao.url().strip_prefix(conexao::CAMINHO_PEDIDOS)?;
    let recebido = consulta.strip_prefix("?recebido=")?.parse().ok()?;
    (requisicao.method() == &Method::Get).then_some(recebido)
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
        // A busca de pedidos exige o token, e ninguém cria pedidos por aqui.
        assert!(enviar(porta, "/pedidos?recebido=0", "").starts_with("HTTP/1.1 401"));
        assert!(enviar(porta, "/pedidos?recebido=0", &certo).starts_with("HTTP/1.1 404"));
        assert!(recebe.recv_timeout(Duration::from_millis(50)).is_err());
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn escuta_somente_nesta_maquina() {
        let (servidor, _) = escutar().unwrap();
        assert!(servidor.server_addr().to_ip().unwrap().ip().is_loopback());
    }
}
