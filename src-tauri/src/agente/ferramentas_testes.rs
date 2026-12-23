use std::cell::RefCell;

use super::*;
use crate::sistema::Instalado;

/// Um computador de mentira que anota tudo o que fizeram nele.
#[derive(Default)]
pub struct Falso {
    pub feito: RefCell<Vec<String>>,
    pub em_uso: Option<App>,
    pub janela: Vec<Elemento>,
}

impl Falso {
    pub fn anotar(&self, acao: String) {
        self.feito.borrow_mut().push(acao);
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
    let apontar = |ponto: Option<Ponto>| {
        let onde = if ponto.is_some() {
            "no alvo"
        } else {
            "na pílula"
        };
        falso.anotar(format!("cursor {onde}"));
    };
    let mut maos = Maos::novas(&falso, &apontar);
    for passo in [
        chamada("abrir_app", json!({ "nome": "Notas" })),
        chamada("novo_documento", json!({})),
        chamada("escrever_texto", json!({ "texto": "oi" })),
    ] {
        assert!(maos.atender(passo).resultado.is_ok());
    }
    let esperado = [
        "cursor na pílula",
        "abrir Notas",
        "cursor na pílula",
        "novo em Notas",
        "cursor no alvo",
        "escrever oi em Notas",
    ];
    assert_eq!(*falso.feito.borrow(), esperado);
}

#[test]
fn as_travas_valem_antes_de_qualquer_acao() {
    let falso = Falso {
        em_uso: Some(app("Terminal")),
        ..Falso::default()
    };
    let apontar = |_: Option<Ponto>| falso.anotar("cursor".into());
    let mut maos = Maos::novas(&falso, &apontar);
    for passo in [
        chamada("abrir_app", json!({ "nome": "Nubank" })),
        chamada("escrever_texto", json!({ "texto": "ls" })),
        chamada("ler_janela", json!({})),
        chamada("rodar_comando", json!({ "comando": "ls" })),
        chamada("escrever_texto", json!({ "texto": "" })),
        chamada("abrir_app", json!({})),
    ] {
        assert!(maos.atender(passo).resultado.is_err());
    }
    assert!(falso.feito.borrow().is_empty());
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
    let lido = Maos::novas(&falso, &|_| {})
        .atender(chamada("ler_janela", json!({})))
        .resultado
        .unwrap();
    assert!(lido.contains("campo: Nome = Ana"));
    assert!(lido.contains("campo: Senha\\n"));
    assert!(!lido.contains("abacaxi") && !lido.contains("123456"));
}

#[test]
fn cada_ferramenta_declarada_existe_de_verdade() {
    for ferramenta in declaracoes() {
        let exemplo = json!({ "nome": "x", "texto": "x" });
        let pedido = json!({ "nome": ferramenta.nome, "argumentos": exemplo });
        assert!(
            serde_json::from_value::<Ferramenta>(pedido).is_ok(),
            "{}",
            ferramenta.nome
        );
    }
}
