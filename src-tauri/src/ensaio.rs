//! Ensaios sem o Gemini: o Sim/Não e o formulário de teste.

use std::time::Duration;

use serde_json::json;
use tauri::{AppHandle, State};

use crate::acompanhamento::{EmCurso, Pilula, Vez};
use crate::agente::motor::{Chamada, Falha};
use crate::agente::{Acompanhante, Andamento, Desfecho, Maos, Pergunta};
use crate::cursor;
use crate::servidor;
use crate::sistema;

/// Antes da pergunta, para dar tempo de experimentar o Parar.
const TEMPO_PARA_PARAR: Duration = Duration::from_secs(4);

#[tauri::command(async)]
pub fn ensaiar_pergunta(app: AppHandle, em_curso: State<EmCurso>) -> Result<Desfecho, Falha> {
    let (_vez, freio) = Vez::pegar(&em_curso).ok_or(Falha::JaTrabalhando)?;
    let pilula = Pilula {
        app: &app,
        freio: &freio,
    };
    let desfecho = ensaiar(&pilula, &|| freio.dormir(TEMPO_PARA_PARAR), &|| {
        freio.puxado()
    });
    cursor::encerrar(&app);
    desfecho
}

/// As mesmas ferramentas que o Gemini usa, numa ordem fixa. Não clica em Enviar.
#[tauri::command(async)]
pub fn ensaiar_formulario(app: AppHandle, em_curso: State<EmCurso>) -> Result<Desfecho, Falha> {
    let (_vez, freio) = Vez::pegar(&em_curso).ok_or(Falha::JaTrabalhando)?;
    let pilula = Pilula {
        app: &app,
        freio: &freio,
    };
    let sistema = sistema::Atual::novo(freio.clone(), servidor::formulario(&app));
    let desfecho = preencher(&mut Maos::novas(&sistema, &pilula, &freio));
    cursor::encerrar(&app);
    desfecho
}

fn preencher(maos: &mut Maos) -> Result<Desfecho, Falha> {
    let passos = [
        ("abrir_formulario_de_teste", json!({})),
        (
            "preencher_campo",
            json!({ "campo": "Nome", "valor": "Ana" }),
        ),
        (
            "preencher_campo",
            json!({ "campo": "Cidade", "valor": "Joinville" }),
        ),
        (
            "preencher_campo",
            json!({ "campo": "Mensagem", "valor": "Oi, isto é um teste." }),
        ),
    ];
    for (nome, argumentos) in passos {
        let chamada = Chamada {
            id: nome.into(),
            nome: nome.into(),
            argumentos,
        };
        if let Err(motivo) = maos.atender(chamada)?.resultado {
            log::warn!("ensaio do formulário parou em {nome}");
            return Ok(Desfecho::nao_cumprido(motivo));
        }
    }
    Ok(Desfecho::cumprido("Preenchi o formulário. Não enviei."))
}

fn ensaiar(
    acompanhante: &dyn Acompanhante,
    esperar: &dyn Fn(),
    parado: &dyn Fn() -> bool,
) -> Result<Desfecho, Falha> {
    acompanhante.andar(Andamento {
        frase: "Ensaiando um pedido".into(),
        detalhe: "A pergunta vem em seguida".into(),
        icone: "ajudante",
    });
    acompanhante.apontar(None);
    esperar();
    if parado() {
        return Err(Falha::Parado);
    }
    acompanhante.confirmar(Pergunta {
        botao: "Enviar".into(),
        app: "Ensaio".into(),
        janela: "nada é enviado".into(),
    })?;
    Ok(Desfecho::cumprido("Você disse Sim. Nada foi enviado."))
}
