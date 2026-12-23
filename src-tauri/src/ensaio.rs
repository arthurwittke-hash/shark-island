//! Ensaio do Sim/Não: a pergunta de verdade, sem o Gemini e sem tocar em nada.

use std::time::Duration;

use tauri::{AppHandle, State};

use crate::acompanhamento::{EmCurso, Pilula, Vez};
use crate::agente::motor::Falha;
use crate::agente::{Acompanhante, Andamento, Desfecho, Pergunta};
use crate::cursor;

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
