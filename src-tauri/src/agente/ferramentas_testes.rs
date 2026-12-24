use std::cell::RefCell;
use std::rc::Rc;

use super::*;
use crate::sistema::{Botao, CampoDeTela, Instalado, ID_DO_NAVEGADOR};

/// Um computador de mentira, com a pessoa junto, que anota tudo o que fizeram nele.
pub struct Falso {
    pub feito: Rc<RefCell<Vec<String>>>,
    pub em_uso: Option<App>,
    pub janela: Vec<Elemento>,
    pub botoes: Vec<&'static str>,
    /// O que a pessoa responde às perguntas.
    pub resposta: Result<(), Falha>,
    /// A pessoa aperta Parar quando lê esta frase.
    pub parar_em: &'static str,
    pub freio: Freio,
}

impl Default for Falso {
    fn default() -> Self {
        Self {
            feito: Rc::default(),
            em_uso: None,
            janela: Vec::new(),
            botoes: Vec::new(),
            resposta: Ok(()),
            parar_em: "",
            freio: Freio::default(),
        }
    }
}

impl Falso {
    fn anotar(&self, acao: String) {
        self.feito.borrow_mut().push(acao);
    }

    pub fn tudo(&self) -> Vec<String> {
        self.feito.borrow().clone()
    }

    /// Sem os movimentos do cursor.
    pub fn acoes(&self) -> Vec<String> {
        let mut feito = self.tudo();
        feito.retain(|acao| !acao.starts_with("cursor"));
        feito
    }
}

impl Acompanhante for Falso {
    fn andar(&self, passo: Andamento) {
        if passo.frase == self.parar_em {
            self.freio.puxar();
        }
    }
    fn apontar(&self, onde: Option<Ponto>) {
        let lugar = onde.map_or("na pílula", |_| "no alvo");
        self.anotar(format!("cursor {lugar}"));
    }
    fn confirmar(&self, pergunta: Pergunta) -> Result<(), Falha> {
        self.anotar(format!("perguntar {} em {}", pergunta.botao, pergunta.app));
        self.resposta
    }
}

struct CampoFalso {
    nome: String,
    feito: Rc<RefCell<Vec<String>>>,
}

impl CampoDeTela for CampoFalso {
    fn onde(&self) -> Option<Ponto> {
        Some(Ponto { x: 3.0, y: 4.0 })
    }
    fn preencher(&self, valor: &str, _: &Freio) -> Result<(), String> {
        let feito = format!("preencher {} com {valor}", self.nome);
        self.feito.borrow_mut().push(feito);
        Ok(())
    }
}

struct BotaoFalso {
    nome: String,
    feito: Rc<RefCell<Vec<String>>>,
}

impl Botao for BotaoFalso {
    fn papel(&self) -> Papel {
        Papel::Botao
    }
    fn nome(&self) -> &str {
        &self.nome
    }
    fn janela(&self) -> &str {
        "Janela"
    }
    fn onde(&self) -> Option<Ponto> {
        Some(Ponto { x: 1.0, y: 2.0 })
    }
    fn clicar(&self) -> Result<(), String> {
        self.feito
            .borrow_mut()
            .push(format!("clicar {}", self.nome));
        Ok(())
    }
}

pub fn app(nome: &str) -> App {
    App {
        nome: nome.into(),
        identificador: format!("teste.{nome}"),
        processo: 1,
    }
}

impl Sistema for Falso {
    fn achar_app(&self, nome: &str) -> Result<Instalado, String> {
        Ok(Instalado {
            nome: nome.into(),
            identificador: format!("teste.{nome}"),
            caminho: String::new(),
        })
    }
    fn abrir_app(&self, instalado: &Instalado) -> Result<App, String> {
        self.anotar(format!("abrir {}", instalado.nome));
        Ok(app(&instalado.nome))
    }
    fn app_em_uso(&self) -> Option<App> {
        self.em_uso.clone()
    }
    fn novo_documento(&self, app: &App) -> Result<(), String> {
        self.anotar(format!("novo em {}", app.nome));
        Ok(())
    }
    fn escrever(&self, app: &App, texto: &str) -> Result<(), String> {
        self.anotar(format!("escrever {texto} em {}", app.nome));
        Ok(())
    }
    fn ler_janela(&self, _: &App) -> Result<Vec<Elemento>, String> {
        Ok(self.janela.clone())
    }
    fn achar_botao(&self, _: &App, nome: &str) -> Result<Box<dyn Botao>, String> {
        let achado = self.botoes.iter().find(|botao| **botao == nome);
        let nome = achado.ok_or("Não há esse botão.")?.to_string();
        let feito = self.feito.clone();
        Ok(Box::new(BotaoFalso { nome, feito }))
    }
    fn achar_campo(&self, _: &App, nome: &str) -> Result<Box<dyn CampoDeTela>, String> {
        let feito = self.feito.clone();
        Ok(Box::new(CampoFalso {
            nome: nome.into(),
            feito,
        }))
    }
    fn abrir_formulario(&self) -> Result<App, String> {
        self.anotar("abrir formulário".into());
        Ok(App {
            nome: NAVEGADOR.into(),
            identificador: ID_DO_NAVEGADOR.into(),
            processo: 1,
        })
    }
    fn onde(&self, alvo: Alvo) -> Option<Ponto> {
        matches!(alvo, Alvo::Escrever(_)).then_some(Ponto { x: 1.0, y: 2.0 })
    }
}

pub fn chamada(nome: &str, argumentos: Value) -> Chamada {
    Chamada {
        id: "1".into(),
        nome: nome.into(),
        argumentos,
    }
}

#[test]
fn trabalha_no_app_que_abriu() {
    let falso = Falso::default();
    let mut maos = Maos::novas(&falso, &falso, &falso.freio);
    for passo in [
        chamada("abrir_app", json!({ "nome": "Notas" })),
        chamada("novo_documento", json!({})),
        chamada("escrever_texto", json!({ "texto": "oi" })),
    ] {
        assert!(maos.atender(passo).unwrap().resultado.is_ok());
    }
    let esperado = [
        "cursor na pílula",
        "abrir Notas",
        "cursor na pílula",
        "novo em Notas",
        "cursor no alvo",
        "escrever oi em Notas",
    ];
    assert_eq!(falso.tudo(), esperado);
}

#[test]
fn as_travas_valem_antes_de_qualquer_acao() {
    let falso = Falso {
        em_uso: Some(app("Terminal")),
        botoes: vec!["Cancelar"],
        ..Falso::default()
    };
    let mut maos = Maos::novas(&falso, &falso, &falso.freio);
    for passo in [
        chamada("abrir_app", json!({ "nome": "Nubank" })),
        chamada("escrever_texto", json!({ "texto": "ls" })),
        chamada("ler_janela", json!({})),
        chamada("rodar_comando", json!({ "comando": "ls" })),
        chamada("escrever_texto", json!({ "texto": "" })),
        chamada("clicar_botao", json!({ "nome": "Cancelar" })),
        chamada("abrir_app", json!({})),
    ] {
        assert!(maos.atender(passo).unwrap().resultado.is_err());
    }
    assert!(falso.tudo().is_empty());
}

#[test]
fn pergunta_antes_do_clique_que_pode_ter_consequencia() {
    let falso = Falso {
        em_uso: Some(app("Notas")),
        botoes: vec!["Enviar", "Cancelar"],
        ..Falso::default()
    };
    let mut maos = Maos::novas(&falso, &falso, &falso.freio);
    for nome in ["Cancelar", "Enviar"] {
        let retorno = maos.atender(chamada("clicar_botao", json!({ "nome": nome })));
        assert!(retorno.unwrap().resultado.is_ok());
    }
    let ausente = maos.atender(chamada("clicar_botao", json!({ "nome": "Salvar" })));
    assert!(ausente.unwrap().resultado.is_err());
    let esperado = [
        "cursor no alvo",
        "clicar Cancelar",
        "cursor no alvo",
        "perguntar Enviar em Notas",
        "clicar Enviar",
    ];
    assert_eq!(falso.tudo(), esperado);
}

#[test]
fn preenche_o_formulario_no_navegador_sem_enviar_nem_usar_senhas() {
    let falso = Falso::default();
    let mut maos = Maos::novas(&falso, &falso, &falso.freio);
    let mut usar = |nome, argumentos| maos.atender(chamada(nome, argumentos)).unwrap();
    assert!(usar("abrir_formulario_de_teste", json!({}))
        .resultado
        .is_ok());
    let nome = json!({ "campo": "Nome", "valor": "Ana" });
    assert!(usar("preencher_campo", nome).resultado.is_ok());
    let senha = json!({ "campo": "Senha", "valor": "abc" });
    assert!(usar("preencher_campo", senha).resultado.is_err());
    let escrever = usar("escrever_texto", json!({ "texto": "x" }));
    assert!(
        escrever.resultado.is_err(),
        "escrever fora dos campos do navegador segue bloqueado"
    );
    assert_eq!(
        falso.acoes(),
        ["abrir formulário", "preencher Nome com Ana"]
    );
}

#[test]
fn a_leitura_sai_sem_segredos() {
    let campo = |nome: &str, valor: &str| Elemento {
        papel: Papel::Campo,
        nome: nome.into(),
        valor: valor.into(),
    };
    let falso = Falso {
        em_uso: Some(app("Notas")),
        janela: vec![
            campo("Nome", "Ana"),
            campo("Senha", "abacaxi"),
            campo("", "codigo 123456"),
        ],
        ..Falso::default()
    };
    let lido = Maos::novas(&falso, &falso, &falso.freio)
        .atender(chamada("ler_janela", json!({})))
        .unwrap()
        .resultado
        .unwrap();
    assert!(lido.contains("campo: Nome = Ana"));
    assert!(lido.contains("campo: Senha\\n"));
    assert!(!lido.contains("abacaxi") && !lido.contains("123456"));
}

#[test]
fn cada_ferramenta_declarada_existe_de_verdade() {
    for ferramenta in declaracoes() {
        let exemplo = json!({ "nome": "x", "texto": "x", "campo": "x", "valor": "x" });
        let pedido = json!({ "nome": ferramenta.nome, "argumentos": exemplo });
        assert!(
            serde_json::from_value::<Ferramenta>(pedido).is_ok(),
            "{}",
            ferramenta.nome
        );
    }
}
