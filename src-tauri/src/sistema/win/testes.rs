//! Usam o Bloco de Notas e o Edge de verdade. Rodam no Windows do GitHub.

use std::sync::{Mutex, MutexGuard, PoisonError};

use tiny_http::{Header, Response, Server};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

use super::elemento::Automacao;
use super::*;
use crate::sistema::Papel;

/// Um de cada vez: os dois mexem na janela que está na frente.
static TELA: Mutex<()> = Mutex::new(());

fn com_a_tela() -> MutexGuard<'static, ()> {
    TELA.lock().unwrap_or_else(PoisonError::into_inner)
}

fn computador(formulario: &str) -> Windows {
    Windows::novo(Freio::default(), formulario.into())
}

/// Conta na saída do teste como o Windows descreve a janela da frente do app.
fn mostrar(app: &App) {
    let uia = Automacao::ligar().unwrap();
    let Some(janela) = apps::janela_do_processo(app.processo as u32) else {
        return println!("{} sem janela", app.nome);
    };
    println!("{} [{}]", app.nome, apps::classe(janela));
    let mut linhas = 0;
    janela::percorrer(&uia, &uia.da_janela(janela).unwrap(), |visto| {
        println!(
            "  {} {:?} código={:?} valor={:?} só leitura={}",
            visto.tipo.0, visto.nome, visto.codigo, visto.valor, visto.so_leitura
        );
        linhas += 1;
        janela::Rumo::seguir_se(linhas < 150)
    });
}

fn escrito(sistema: &Windows, app: &App) -> Vec<String> {
    let lidos = sistema.ler_janela(app).unwrap();
    let campos = lidos.into_iter().filter(|lido| lido.papel == Papel::Campo);
    campos.map(|campo| campo.valor).collect()
}

struct Aberto(App);

impl Drop for Aberto {
    fn drop(&mut self) {
        unsafe {
            if let Ok(processo) = OpenProcess(PROCESS_TERMINATE, false, self.0.processo as u32) {
                let _ = TerminateProcess(processo, 0);
                let _ = CloseHandle(processo);
            }
        }
    }
}

#[test]
#[ignore = "abre, usa e fecha o Bloco de Notas de verdade"]
fn escreve_no_bloco_de_notas_sem_apagar_nada() {
    let _tela = com_a_tela();
    let sistema = computador("");
    let instalado = sistema.achar_app("Bloco de Notas").unwrap();
    println!("{instalado:?}");
    let aberto = Aberto(sistema.abrir_app(&instalado).unwrap());
    let app = &aberto.0;
    let programa = apps::programa_do(app.processo as u32).unwrap();
    assert!(programa
        .to_string_lossy()
        .to_lowercase()
        .ends_with("notepad.exe"));

    let novo = sistema.novo_documento(app);
    mostrar(app);
    assert_eq!(novo, Ok(()));
    assert!(sistema.onde(Alvo::Escrever(app)).is_some());
    let texto = "Olá do tubarão! 🦈\nSegunda linha.";
    assert_eq!(sistema.escrever(app, texto), Ok(()));
    assert!(escrito(&sistema, app).contains(&texto.to_owned()));

    // Com texto na página, nada é escrito por cima.
    let recusa = sistema.escrever(app, "outro").unwrap_err();
    assert!(recusa.contains("Já há texto"), "{recusa}");

    // O Bloco de Notas pergunta se salva. Quem responde é a pessoa, ou um clique com o Sim dela.
    let espera = sistema.novo_documento(app);
    mostrar(app);
    if espera.is_err() {
        let nomes = ["Cancelar", "Cancel"];
        let cancelar = nomes
            .iter()
            .find_map(|nome| sistema.achar_botao(app, nome).ok())
            .expect("o botão de cancelar");
        assert!(cancelar.onde().is_some());
        assert_eq!(cancelar.clicar(), Ok(()));
        janela::esperar(&sistema.freio, || {
            sistema
                .achar_botao(app, cancelar.nome())
                .is_err()
                .then_some(())
        })
        .expect("a pergunta sumir");
        assert!(escrito(&sistema, app).contains(&texto.to_owned()));
    }
    assert!(sistema.achar_botao(app, "Botão que não existe").is_err());
}

/// O formulário de verdade, servido como o app faz.
fn servir_formulario() -> String {
    let servidor = Server::http("127.0.0.1:0").unwrap();
    let endereco = format!("http://{}/formulario", servidor.server_addr());
    std::thread::spawn(move || {
        for requisicao in servidor.incoming_requests() {
            let tipo = Header::from_bytes("Content-Type", "text/html; charset=utf-8").unwrap();
            let pagina = Response::from_string(include_str!("../../formulario.html"));
            let _ = requisicao.respond(pagina.with_header(tipo));
        }
    });
    endereco
}

#[test]
#[ignore = "abre o formulário de teste no Edge de verdade"]
fn preenche_e_clica_so_no_formulario_de_teste() {
    let _tela = com_a_tela();
    let endereco = servir_formulario();
    let sistema = computador(&endereco);
    let aberto = sistema.abrir_formulario();
    if let Some(janela) = apps::janela_do_programa("msedge") {
        mostrar(&App {
            nome: NAVEGADOR.into(),
            identificador: ID_DO_NAVEGADOR.into(),
            processo: apps::processo_da(janela) as i32,
        });
    }
    let app = &aberto.unwrap();
    let preencher = |nome: &str, valor: &str| {
        let campo = sistema.achar_campo(app, nome)?;
        assert!(campo.onde().is_some(), "{nome} sem lugar");
        campo.preencher(valor, &sistema.freio)
    };
    assert_eq!(preencher("Nome", "Ana"), Ok(()));
    assert_eq!(preencher("Mensagem", "Oi,\nisto é um teste."), Ok(()));
    let recusa = preencher("Nome", "Bia").unwrap_err();
    assert!(recusa.contains("não apago"), "{recusa}");
    assert!(preencher("Senha", "x").is_err());
    let escrito = escrito(&sistema, app);
    assert!(escrito.contains(&"Ana".to_owned()), "{escrito:?}");

    let opcao = sistema.achar_botao(app, "Quero receber novidades").unwrap();
    assert_eq!(opcao.papel(), Papel::Opcao);
    let enviar = sistema.achar_botao(app, "Enviar").unwrap();
    assert_eq!(enviar.papel(), Papel::Botao);
    assert_eq!(enviar.clicar(), Ok(()));
    janela::esperar(&sistema.freio, || {
        let lidos = sistema.ler_janela(app).ok()?;
        let avisou = |lido: &Elemento| lido.nome.contains("Enviado (de mentira)");
        lidos.iter().any(avisou).then_some(())
    })
    .expect("o aviso da página depois do clique");

    // Já aberto na frente: não abre outra vez, e o que foi preenchido continua lá.
    sistema.abrir_formulario().unwrap();
    assert!(self::escrito(&sistema, app).contains(&"Ana".to_owned()));

    // Para quem espera outro endereço, a mesma página está bloqueada.
    let outro = computador(&format!("{endereco}?x=1"));
    let bloqueado = outro.ler_janela(app).unwrap_err();
    assert!(bloqueado.starts_with("Bloqueado"), "{bloqueado}");
    assert!(outro.achar_campo(app, "Cidade").is_err());
    assert!(outro.achar_botao(app, "Enviar").is_err());
}
