//! Leva o pedido escrito na pílula até o canal da sessão do Claude Code.
//!
//! Um pedido só nasce em `enviar_pedido`, chamado pela interface. O servidor
//! local apenas entrega: nenhum endereço dele aceita pedidos novos.

use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Manager};

const LIMITE_DE_LETRAS: usize = 2000;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Pedido {
    id: u64,
    texto: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Recusa {
    Invalido,
    /// Nenhuma sessão está ouvindo. O pedido não fica guardado para depois.
    SemSessao,
    /// Havia uma sessão, mas ela não confirmou que recebeu.
    SemResposta,
}

/// O que o canal leva de volta a cada busca.
#[derive(Debug, PartialEq)]
pub enum Entrega {
    Pedido(Pedido),
    Nada,
    OutraSessaoAssumiu,
}

pub struct Prazos {
    /// Quanto uma busca espera por um pedido antes de voltar vazia.
    pub busca: Duration,
    /// Cobre o instante entre uma busca do canal e a seguinte.
    pub sessao: Duration,
    pub confirmacao: Duration,
}

impl Default for Prazos {
    fn default() -> Self {
        Self {
            busca: Duration::from_secs(20),
            sessao: Duration::from_millis(1500),
            confirmacao: Duration::from_secs(3),
        }
    }
}

#[derive(Default)]
struct Balcao {
    pedido: Option<Pedido>,
    ouvindo: bool,
    /// Muda a cada busca, para a sessão mais nova tomar o lugar da antiga.
    vez: u64,
    ultimo_id: u64,
    confirmado: u64,
}

#[derive(Default)]
pub struct Pedidos {
    balcao: Mutex<Balcao>,
    mudou: Condvar,
    prazos: Prazos,
}

impl Pedidos {
    /// Só devolve `Ok` depois que o canal confirma que recebeu.
    fn enviar(&self, texto: &str) -> Result<(), Recusa> {
        let texto = texto.trim();
        if texto.is_empty() || texto.chars().count() > LIMITE_DE_LETRAS {
            return Err(Recusa::Invalido);
        }
        let mut balcao = self.esperar(self.balcao(), self.prazos.sessao, |b| {
            b.ouvindo && b.pedido.is_none()
        });
        if !balcao.ouvindo || balcao.pedido.is_some() {
            return Err(Recusa::SemSessao);
        }
        balcao.ultimo_id += 1;
        balcao.confirmado = 0;
        let id = balcao.ultimo_id;
        balcao.pedido = Some(Pedido {
            id,
            texto: texto.to_owned(),
        });
        self.mudou.notify_all();

        let mut balcao = self.esperar(balcao, self.prazos.confirmacao, |b| b.confirmado == id);
        if balcao.confirmado == id {
            return Ok(());
        }
        balcao.pedido = None;
        Err(Recusa::SemResposta)
    }

    /// Uma busca do canal: confirma o pedido anterior e espera o próximo.
    pub fn buscar(&self, recebido: u64) -> Entrega {
        let mut balcao = self.balcao();
        balcao.confirmado = recebido;
        balcao.ouvindo = true;
        balcao.vez += 1;
        let minha_vez = balcao.vez;
        self.mudou.notify_all();

        let mut balcao = self.esperar(balcao, self.prazos.busca, |b| {
            b.pedido.is_some() || b.vez != minha_vez
        });
        if balcao.vez != minha_vez {
            return Entrega::OutraSessaoAssumiu;
        }
        balcao.ouvindo = false;
        balcao.pedido.take().map_or(Entrega::Nada, Entrega::Pedido)
    }

    fn balcao(&self) -> MutexGuard<'_, Balcao> {
        self.balcao
            .lock()
            .unwrap_or_else(|envenenado| envenenado.into_inner())
    }

    fn esperar<'a>(
        &self,
        balcao: MutexGuard<'a, Balcao>,
        prazo: Duration,
        pronto: impl Fn(&Balcao) -> bool,
    ) -> MutexGuard<'a, Balcao> {
        self.mudou
            .wait_timeout_while(balcao, prazo, |b| !pronto(b))
            .unwrap_or_else(|envenenado| envenenado.into_inner())
            .0
    }
}

/// `async` tira a espera da thread principal, senão a pílula congelaria.
#[tauri::command(async)]
pub fn enviar_pedido(app: AppHandle, texto: String) -> Result<(), Recusa> {
    app.state::<Pedidos>().enviar(&texto)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    fn pedidos() -> Arc<Pedidos> {
        Arc::new(Pedidos {
            prazos: Prazos {
                busca: Duration::from_millis(400),
                sessao: Duration::from_millis(200),
                confirmacao: Duration::from_millis(200),
            },
            ..Pedidos::default()
        })
    }

    /// Faz o papel do canal: busca, recebe e confirma na busca seguinte.
    fn canal(pedidos: &Arc<Pedidos>) -> thread::JoinHandle<Entrega> {
        let pedidos = pedidos.clone();
        thread::spawn(move || {
            let entrega = pedidos.buscar(0);
            if let Entrega::Pedido(pedido) = &entrega {
                pedidos.buscar(pedido.id);
            }
            entrega
        })
    }

    #[test]
    fn entrega_e_espera_a_confirmacao() {
        let pedidos = pedidos();
        let canal = canal(&pedidos);
        assert_eq!(pedidos.enviar("  abra as Notas \n"), Ok(()));
        let esperado = Pedido {
            id: 1,
            texto: "abra as Notas".into(),
        };
        assert_eq!(canal.join().unwrap(), Entrega::Pedido(esperado));
    }

    #[test]
    fn sem_sessao_recusa_e_nao_guarda_para_depois() {
        let pedidos = pedidos();
        assert_eq!(pedidos.enviar("oi"), Err(Recusa::SemSessao));
        assert_eq!(pedidos.buscar(0), Entrega::Nada);
    }

    #[test]
    fn avisa_quando_a_sessao_some_sem_confirmar() {
        let pedidos = pedidos();
        let ouvinte = pedidos.clone();
        let canal = thread::spawn(move || ouvinte.buscar(0));
        assert_eq!(pedidos.enviar("oi"), Err(Recusa::SemResposta));
        assert!(matches!(canal.join().unwrap(), Entrega::Pedido(_)));
    }

    #[test]
    fn a_sessao_mais_nova_assume() {
        let pedidos = pedidos();
        let antiga = {
            let pedidos = pedidos.clone();
            thread::spawn(move || pedidos.buscar(0))
        };
        thread::sleep(Duration::from_millis(50));
        let nova = canal(&pedidos);
        assert_eq!(antiga.join().unwrap(), Entrega::OutraSessaoAssumiu);
        assert_eq!(pedidos.enviar("oi"), Ok(()));
        assert!(matches!(nova.join().unwrap(), Entrega::Pedido(_)));
    }

    #[test]
    fn recusa_vazio_e_longo_demais() {
        let pedidos = pedidos();
        assert_eq!(pedidos.enviar(" \n "), Err(Recusa::Invalido));
        let longo = "a".repeat(LIMITE_DE_LETRAS + 1);
        assert_eq!(pedidos.enviar(&longo), Err(Recusa::Invalido));
    }
}
