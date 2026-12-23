//! O pedido em curso: mostra cada passo na pílula, faz a pergunta Sim/Não e atende ao Parar.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::agente::motor::Falha;
use crate::agente::{Acompanhante, Andamento, Pergunta};
use crate::freio::Freio;
use crate::sistema::Ponto;
use crate::{cursor, painel};

const PRAZO_DA_RESPOSTA: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct EmCurso {
    /// `None` quando nenhum pedido está sendo feito.
    curso: Mutex<Option<Curso>>,
    /// Nunca recomeça: um número velho não pode responder a uma pergunta nova.
    perguntas_feitas: AtomicU32,
}

#[derive(Default)]
struct Curso {
    freio: Freio,
    pergunta: Option<Pendente>,
}

struct Pendente {
    numero: u32,
    resposta: Sender<bool>,
}

impl EmCurso {
    fn abrir(&self) -> MutexGuard<'_, Option<Curso>> {
        self.curso.lock().unwrap_or_else(|erro| erro.into_inner())
    }

    pub fn ocupado(&self) -> bool {
        self.abrir().is_some()
    }

    fn parar(&self) {
        if let Some(curso) = self.abrir().as_ref() {
            curso.freio.puxar();
        }
    }

    /// Uma pergunta por vez. Devolve o número que a resposta precisa citar.
    fn perguntar(&self, resposta: Sender<bool>) -> Option<u32> {
        let mut aberto = self.abrir();
        let curso = aberto.as_mut()?;
        let numero = self.perguntas_feitas.fetch_add(1, Ordering::Relaxed) + 1;
        curso.pergunta = Some(Pendente { numero, resposta });
        Some(numero)
    }

    /// Um clique atrasado, sobre uma pergunta antiga, não responde a pergunta nova.
    fn responder(&self, numero: u32, sim: bool) {
        let mut aberto = self.abrir();
        let Some(curso) = aberto.as_mut() else { return };
        if let Some(pendente) = curso.pergunta.take_if(|p| p.numero == numero) {
            let _ = pendente.resposta.send(sim);
        }
    }
}

/// Um pedido por vez. Devolve a vez sozinha, mesmo se algo falhar no meio.
pub struct Vez<'a>(&'a EmCurso);

impl<'a> Vez<'a> {
    pub fn pegar(em_curso: &'a EmCurso) -> Option<(Self, Freio)> {
        let mut aberto = em_curso.abrir();
        if aberto.is_some() {
            return None;
        }
        let freio = aberto.insert(Curso::default()).freio.clone();
        Some((Self(em_curso), freio))
    }
}

impl Drop for Vez<'_> {
    fn drop(&mut self) {
        *self.0.abrir() = None;
    }
}

#[tauri::command]
pub fn parar_pedido(app: AppHandle) {
    parar(&app);
}

pub fn parar(app: &AppHandle) {
    app.state::<EmCurso>().parar();
}

#[tauri::command]
pub fn responder_pergunta(numero: u32, sim: bool, em_curso: State<EmCurso>) {
    em_curso.responder(numero, sim);
}

#[derive(Clone, Serialize)]
struct PerguntaNumerada {
    numero: u32,
    #[serde(flatten)]
    pergunta: Pergunta,
}

/// Quem acompanha o pedido é a pílula, com o cursor.
pub struct Pilula<'a> {
    pub app: &'a AppHandle,
    pub freio: &'a Freio,
}

impl Pilula<'_> {
    fn avisar(&self, evento: &str, dados: impl Serialize + Clone) {
        if let Err(erro) = self.app.emit_to(painel::ROTULO, evento, dados) {
            log::error!("a pílula não recebeu {evento}: {erro}");
        }
    }
}

impl Acompanhante for Pilula<'_> {
    fn andar(&self, passo: Andamento) {
        self.avisar("andamento", passo);
    }

    fn apontar(&self, onde: Option<Ponto>) {
        cursor::apontar(self.app, onde, self.freio);
    }

    fn confirmar(&self, pergunta: Pergunta) -> Result<(), Falha> {
        let (envia, recebe) = channel();
        let numero = self
            .app
            .state::<EmCurso>()
            .perguntar(envia)
            .ok_or(Falha::Parado)?;
        log::info!("pergunta {numero}: esperando");
        self.avisar("pergunta", PerguntaNumerada { numero, pergunta });
        let resposta = self.freio.receber(&recebe, PRAZO_DA_RESPOSTA);
        let decisao = decidir(resposta, self.freio.puxado());
        log::info!("pergunta {numero}: {decisao:?}");
        decisao
    }
}

fn decidir(resposta: Option<bool>, parado: bool) -> Result<(), Falha> {
    match resposta {
        _ if parado => Err(Falha::Parado),
        Some(true) => Ok(()),
        Some(false) => Err(Falha::Negado),
        None => Err(Falha::SemResposta),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_um_pedido_por_vez_e_cada_um_com_o_seu_freio() {
        let em_curso = EmCurso::default();
        let (vez, freio) = Vez::pegar(&em_curso).unwrap();
        assert!(Vez::pegar(&em_curso).is_none());
        em_curso.parar();
        assert!(freio.puxado());
        drop(vez);
        let (_vez, novo) = Vez::pegar(&em_curso).unwrap();
        assert!(!novo.puxado());
    }

    #[test]
    fn so_a_resposta_da_pergunta_atual_vale() {
        let em_curso = EmCurso::default();
        let (envia, recebe) = channel();
        assert_eq!(em_curso.perguntar(envia.clone()), None);
        // A pergunta velha é de outro pedido.
        let vez = Vez::pegar(&em_curso).unwrap();
        em_curso.perguntar(envia.clone());
        drop(vez);
        let _vez = Vez::pegar(&em_curso).unwrap();
        let atual = em_curso.perguntar(envia).unwrap();
        em_curso.responder(atual - 1, true);
        assert!(recebe.try_recv().is_err());
        em_curso.responder(atual, false);
        em_curso.responder(atual, true);
        assert_eq!(recebe.try_recv(), Ok(false));
        assert!(recebe.try_recv().is_err());
    }

    #[test]
    fn so_um_sim_autoriza() {
        assert_eq!(decidir(Some(true), false), Ok(()));
        assert_eq!(decidir(Some(false), false), Err(Falha::Negado));
        assert_eq!(decidir(None, false), Err(Falha::SemResposta));
        assert_eq!(decidir(Some(true), true), Err(Falha::Parado));
    }
}
