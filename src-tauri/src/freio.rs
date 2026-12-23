//! O botão Parar. Toda espera do agente passa por aqui, para parar na hora.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const PULSO: Duration = Duration::from_millis(50);

/// Cada pedido tem o seu. As cópias param juntas, e não há como soltar.
#[derive(Clone, Default)]
pub struct Freio(Arc<AtomicBool>);

impl Freio {
    pub fn puxar(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn puxado(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    /// `None` se o freio foi puxado, se o prazo acabou ou se ninguém mais vai responder.
    pub fn receber<T>(&self, origem: &Receiver<T>, prazo: Duration) -> Option<T> {
        let limite = Instant::now() + prazo;
        while !self.puxado() {
            match origem.recv_timeout(PULSO) {
                Ok(valor) => return Some(valor),
                Err(RecvTimeoutError::Timeout) if Instant::now() < limite => {}
                Err(_) => return None,
            }
        }
        None
    }

    /// Faz algo demorado em outra linha de execução. Se parar antes, o resultado é jogado fora.
    pub fn aguardar<T: Send + 'static>(
        &self,
        prazo: Duration,
        tarefa: impl FnOnce() -> T + Send + 'static,
    ) -> Option<T> {
        let (envia, recebe) = channel();
        thread::spawn(move || {
            let _ = envia.send(tarefa());
        });
        self.receber(&recebe, prazo)
    }

    pub fn dormir(&self, tempo: Duration) {
        let limite = Instant::now() + tempo;
        while !self.puxado() && Instant::now() < limite {
            thread::sleep(PULSO.min(limite.saturating_duration_since(Instant::now())));
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const LONGO: Duration = Duration::from_secs(30);

    #[test]
    fn interrompe_qualquer_espera() {
        let freio = Freio::default();
        let copia = freio.clone();
        thread::spawn(move || {
            thread::sleep(PULSO);
            copia.puxar();
        });
        let inicio = Instant::now();
        assert_eq!(freio.aguardar(LONGO, || thread::sleep(LONGO)), None);
        freio.dormir(LONGO);
        assert!(inicio.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn entrega_o_resultado_e_respeita_o_prazo() {
        let freio = Freio::default();
        assert_eq!(freio.aguardar(LONGO, || 7), Some(7));
        assert_eq!(freio.aguardar(PULSO, || thread::sleep(LONGO)), None);
        assert!(!freio.puxado());
    }
}
