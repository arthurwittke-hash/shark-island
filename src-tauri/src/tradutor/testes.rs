use serde_json::{json, Value};

use super::*;

fn traduzir(tradutor: &mut Tradutor, evento: Value) -> Novidade {
    tradutor
        .traduzir(evento.to_string().as_bytes())
        .expect("o evento deveria virar novidade")
}

fn ferramenta(nome: &str, entrada: Value) -> Value {
    json!({
        "hook_event_name": "PreToolUse", "session_id": "s1", "cwd": "/Users/ana/meu-app",
        "tool_name": nome, "tool_input": entrada,
    })
}

fn frase(evento: Value) -> String {
    traduzir(&mut Tradutor::default(), evento).frase
}

#[test]
fn fala_portugues_claro() {
    let arquivo = json!({"file_path": "/Users/ana/meu-app/src/main.ts"});
    assert_eq!(frase(ferramenta("Read", arquivo.clone())), "Lendo main.ts");
    assert_eq!(frase(ferramenta("Edit", arquivo)), "Editando main.ts");
    assert_eq!(
        frase(ferramenta("Bash", json!({"command": "npm test"}))),
        "Rodando os testes"
    );
    assert_eq!(
        frase(json!({"hook_event_name": "PermissionRequest", "tool_name": "Bash"})),
        "Preciso de você"
    );
    assert_eq!(frase(json!({"hook_event_name": "Stop"})), "Terminei");
}

#[test]
fn conta_arquivos_diferentes_na_mesma_sequencia() {
    let mut tradutor = Tradutor::default();
    let editar = |nome: &str| ferramenta("Edit", json!({"file_path": format!("/app/{nome}")}));
    let primeira = traduzir(&mut tradutor, editar("a.ts"));
    traduzir(&mut tradutor, editar("b.ts"));
    traduzir(
        &mut tradutor,
        json!({"hook_event_name": "PostToolUse", "session_id": "s1"}),
    );
    traduzir(&mut tradutor, editar("b.ts"));
    let ultima = traduzir(&mut tradutor, editar("c.ts"));
    assert_eq!(ultima.frase, "Editando 3 arquivos");
    assert_eq!(ultima.grupo, primeira.grupo);

    traduzir(&mut tradutor, ferramenta("Bash", json!({"command": "ls"})));
    assert_eq!(
        traduzir(&mut tradutor, editar("d.ts")).frase,
        "Editando d.ts"
    );
}

#[test]
fn separa_a_sessao_dos_ajudantes() {
    let mut tradutor = Tradutor::default();
    let mut evento = ferramenta("Glob", json!({}));
    let principal = traduzir(&mut tradutor, evento.clone());
    evento["agent_id"] = json!("ajudante-1");
    let ajudante = traduzir(&mut tradutor, evento);
    assert_eq!(principal.sessao, ajudante.sessao);
    assert_ne!(principal.fonte, ajudante.fonte);
}

#[test]
fn nada_sensivel_sai_do_tradutor() {
    const SEGREDO: &str = "sk-ant-SEGREDO";
    let entrada = json!({
        "file_path": "/Users/ana/pasta-privada/config.ts",
        "content": SEGREDO, "old_string": SEGREDO, "new_string": SEGREDO,
        "command": format!("curl -H 'Authorization: {SEGREDO}' https://x"),
        "description": SEGREDO, "url": SEGREDO, "query": SEGREDO, "prompt": SEGREDO,
    });
    let ferramentas = [
        "Read",
        "Edit",
        "Write",
        "Bash",
        "Grep",
        "WebFetch",
        "WebSearch",
        "Agent",
        "Skill",
        "mcp__SEGREDO__x",
        "SEGREDO",
        "TodoWrite",
        "AskUserQuestion",
    ];
    for evento in [
        "PreToolUse",
        "PostToolUse",
        "PermissionRequest",
        "Notification",
        "Stop",
        "UserPromptSubmit",
    ] {
        for nome in ferramentas {
            let bruto = json!({
                "hook_event_name": evento, "session_id": "SEGREDO", "cwd": "/Users/ana/meu-app",
                "tool_name": nome, "tool_input": entrada, "tool_response": SEGREDO,
                "message": SEGREDO, "prompt": SEGREDO, "last_assistant_message": SEGREDO,
                "notification_type": "permission_prompt", "transcript_path": "/pasta-privada/SEGREDO",
            });
            let saida = serde_json::to_string(&traduzir(&mut Tradutor::default(), bruto)).unwrap();
            assert!(!saida.contains("SEGREDO"), "{evento}/{nome}: {saida}");
            assert!(!saida.contains("pasta-privada"), "{evento}/{nome}: {saida}");
        }
    }
}

#[test]
fn encurta_e_limpa_nomes_estranhos() {
    let longo = nome_curto("/a/um-nome-de-arquivo-realmente-muito-comprido.config.ts");
    assert!(longo.chars().count() <= NOME_MAXIMO);
    assert!(longo.contains('…') && longo.ends_with(".ts"));
    assert_eq!(nome_curto("/a/li\nnha\u{7}.ts"), "linha.ts");
}

#[test]
fn ignora_o_que_nao_entende() {
    let mut tradutor = Tradutor::default();
    assert!(tradutor.traduzir(b"isto nao e json").is_none());
    assert!(tradutor
        .traduzir(br#"{"hook_event_name":"Novo"}"#)
        .is_none());
    assert!(tradutor
        .traduzir(br#"{"hook_event_name":"Notification","notification_type":"idle_prompt"}"#)
        .is_none());
}
