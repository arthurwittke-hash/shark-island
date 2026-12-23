use std::sync::mpsc::{channel, Receiver};
use std::thread;

use tiny_http::{Response, Server};

use super::*;

const CHAVE: &str = "chave-de-teste";

struct Recebido {
    chave: String,
    endereco: String,
    corpo: Value,
}

/// Faz o papel do Google: responde na ordem e guarda o que recebeu.
fn google(respostas: Vec<(u16, Value)>) -> (Gemini, Receiver<Recebido>) {
    let servidor = Server::http("127.0.0.1:0").unwrap();
    let endereco = format!("http://{}", servidor.server_addr());
    let (envia, recebe) = channel();
    thread::spawn(move || {
        for (codigo, resposta) in respostas {
            let mut requisicao = servidor.recv().unwrap();
            let chave = requisicao
                .headers()
                .iter()
                .find(|cabecalho| cabecalho.field.equiv(CABECALHO_DA_CHAVE))
                .map(|cabecalho| cabecalho.value.to_string());
            let corpo = serde_json::from_reader(requisicao.as_reader()).unwrap_or_default();
            let _ = envia.send(Recebido {
                chave: chave.unwrap_or_default(),
                endereco: requisicao.url().to_owned(),
                corpo,
            });
            let resposta = Response::from_string(resposta.to_string()).with_status_code(codigo);
            requisicao.respond(resposta).unwrap();
        }
    });
    let ferramentas = [Declaracao {
        nome: "abrir_app",
        descricao: "Abre um app",
        parametros: json!({ "type": "object" }),
    }];
    let mut gemini = Gemini::novo(
        CHAVE.into(),
        "Seja breve.",
        &ferramentas,
        Freio::default(),
        Modo::default(),
    );
    gemini.acesso = Acesso::novo(&endereco, CHAVE.into());
    (gemini, recebe)
}

fn pedido() -> Entrada {
    Entrada::Pedido("abra as Notas".into())
}

#[test]
fn pede_a_ferramenta_e_devolve_o_resultado_com_a_conversa_inteira() {
    let pensamento = json!({ "type": "thought", "signature": "abc=" });
    let chamada = json!({
        "type": "function_call", "id": "c1", "name": "abrir_app",
        "arguments": { "nome": "Notas" },
    });
    let fala = json!({ "type": "model_output", "content": [{ "type": "text", "text": "Abri." }] });
    let (mut gemini, recebidos) = google(vec![
        (
            200,
            json!({ "status": "requires_action", "steps": [pensamento, chamada] }),
        ),
        (200, json!({ "status": "completed", "steps": [fala] })),
    ]);

    let esperada = Chamada {
        id: "c1".into(),
        nome: "abrir_app".into(),
        argumentos: json!({ "nome": "Notas" }),
    };
    assert_eq!(
        gemini.avancar(pedido()),
        Ok(Passo::Chamadas(vec![esperada]))
    );
    let retorno = Retorno {
        id: "c1".into(),
        nome: "abrir_app".into(),
        resultado: Ok("aberto".into()),
    };
    let fim = gemini.avancar(Entrada::Retornos(vec![retorno]));
    assert_eq!(fim, Ok(Passo::Fim("Abri.".into())));

    let primeira = recebidos.recv().unwrap();
    assert_eq!(primeira.chave, CHAVE);
    assert_eq!(primeira.endereco, "/interactions");
    assert_eq!(primeira.corpo["model"], Modo::default().modelo());
    assert_eq!(primeira.corpo["store"], false);
    assert_eq!(primeira.corpo["tools"][0]["name"], "abrir_app");
    let segunda = recebidos.recv().unwrap().corpo;
    let tipos: Vec<_> = segunda["input"]
        .as_array()
        .unwrap()
        .iter()
        .map(|passo| passo["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        tipos,
        ["user_input", "thought", "function_call", "function_result"]
    );
    assert_eq!(segunda["input"][1]["signature"], "abc=");
    assert_eq!(segunda["input"][3]["call_id"], "c1");
}

#[test]
fn para_no_limite_gratis_sem_insistir() {
    let (mut gemini, recebidos) = google(vec![(429, json!({}))]);
    assert_eq!(gemini.avancar(pedido()), Err(Falha::LimiteGratis));
    assert_eq!(recebidos.iter().count(), 1);
}

#[test]
fn tenta_de_novo_uma_vez_quando_o_servico_esta_ocupado() {
    let fala = json!({ "type": "model_output", "content": [{ "type": "text", "text": "Oi" }] });
    let (mut gemini, _) = google(vec![(503, json!({})), (200, json!({ "steps": [fala] }))]);
    assert_eq!(gemini.avancar(pedido()), Ok(Passo::Fim("Oi".into())));
}

#[test]
fn entende_os_erros_do_google() {
    let invalida = r#"{"error":{"details":[{"reason":"API_KEY_INVALID"}]}}"#;
    assert_eq!(classificar(400, invalida), Falha::ChaveRecusada);
    assert_eq!(classificar(401, ""), Falha::ChaveRecusada);
    let verificar = "FREE_TIER_VERIFICATION_REQUIRED";
    assert_eq!(classificar(403, verificar), Falha::ContaNaoVerificada);
    assert_eq!(classificar(400, "outro"), Falha::RespostaEstranha);
}

#[test]
fn resposta_vazia_ou_sem_internet_vira_falha() {
    let (mut gemini, _) = google(vec![(200, json!({ "steps": [] }))]);
    assert_eq!(gemini.avancar(pedido()), Err(Falha::RespostaEstranha));
    gemini.acesso = Acesso::novo("http://127.0.0.1:1", CHAVE.into());
    assert_eq!(gemini.avancar(pedido()), Err(Falha::SemInternet));
}

#[test]
fn parar_nao_espera_a_resposta() {
    // Aceita a conexão e nunca responde.
    let mudo = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = format!("http://{}", mudo.local_addr().unwrap());
    let freio = Freio::default();
    let mut gemini = Gemini::novo(CHAVE.into(), "", &[], freio.clone(), Modo::default());
    gemini.acesso = Acesso::novo(&endereco, CHAVE.into());
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(200));
        freio.puxar();
    });
    let inicio = std::time::Instant::now();
    let passo = gemini.avancar(Entrada::Pedido("oi".into()));
    assert_eq!(passo, Err(Falha::Parado));
    assert!(inicio.elapsed() < Duration::from_secs(3));
}

#[test]
fn cada_modo_pede_o_seu_modelo_e_esforco() {
    for (nome, modelo, raciocinio) in [
        ("leve", "gemini-3.5-flash-lite", "low"),
        ("padrao", "gemini-helium", "low"),
        ("arduo", "gemini-helium", "high"),
    ] {
        let modo: Modo = serde_json::from_value(json!(nome)).unwrap();
        let gemini = Gemini::novo(CHAVE.into(), "", &[], Freio::default(), modo);
        let corpo = gemini.corpo();
        assert_eq!(corpo["model"], modelo);
        assert_eq!(corpo["generation_config"]["thinking_level"], raciocinio);
    }
}
