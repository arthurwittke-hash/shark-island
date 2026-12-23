//! O que o modelo pode fazer. Se não está aqui, ele não consegue.

use serde::Deserialize;
use serde_json::{json, Value};

use super::motor::{Chamada, Declaracao, Retorno};
use super::travas;
use crate::sistema::{Alvo, App, Elemento, Papel, Ponto, Sistema};

/// Mostra onde a próxima ação vai acontecer, antes de ela acontecer.
pub type Apontar<'a> = dyn Fn(Option<Ponto>) + 'a;

const LIMITE_DE_TEXTO: usize = 5_000;
const LIMITE_POR_ELEMENTO: usize = 500;
const LIMITE_DA_JANELA: usize = 6_000;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "nome", content = "argumentos", rename_all = "snake_case")]
enum Ferramenta {
    AbrirApp { nome: String },
    NovoDocumento {},
    EscreverTexto { texto: String },
    LerJanela {},
}

pub fn declaracoes() -> Vec<Declaracao> {
    let texto = |descricao: &str| json!({ "type": "string", "description": descricao });
    vec![
        Declaracao {
            nome: "abrir_app",
            descricao: "Abre um app do computador e passa a trabalhar nele.",
            parametros: objeto(json!({ "nome": texto("Nome do app, como 'Editor de Texto'") })),
        },
        Declaracao {
            nome: "novo_documento",
            descricao: "Cria um documento em branco no app atual, como em Arquivo > Novo. \
                        Use antes de escrever, para não mexer em um documento que já existia.",
            parametros: objeto(json!({})),
        },
        Declaracao {
            nome: "escrever_texto",
            descricao:
                "Escreve no ponto do cursor do app atual. Não apaga nada e não aperta Enter.",
            parametros: objeto(json!({ "texto": texto("O texto exato a escrever") })),
        },
        Declaracao {
            nome: "ler_janela",
            descricao: "Lê o que está visível na janela do app atual. Use só se precisar.",
            parametros: objeto(json!({})),
        },
    ]
}

fn objeto(propriedades: Value) -> Value {
    let obrigatorias: Vec<&String> = propriedades
        .as_object()
        .into_iter()
        .flat_map(|p| p.keys())
        .collect();
    json!({ "type": "object", "properties": propriedades, "required": obrigatorias })
}

/// Executa as chamadas do modelo, sempre passando pelas travas.
pub struct Maos<'a> {
    sistema: &'a dyn Sistema,
    apontar: &'a Apontar<'a>,
    /// Fixo durante o pedido: se a pessoa trocar de janela, o texto não vai parar em outro app.
    alvo: Option<App>,
}

impl<'a> Maos<'a> {
    pub fn novas(sistema: &'a dyn Sistema, apontar: &'a Apontar<'a>) -> Self {
        Self {
            sistema,
            apontar,
            alvo: sistema.app_em_uso(),
        }
    }

    pub fn atender(&mut self, chamada: Chamada) -> Retorno {
        let pedido = json!({ "nome": chamada.nome, "argumentos": chamada.argumentos });
        let resultado = serde_json::from_value(pedido)
            .map_err(|_| "Ferramenta ou argumentos desconhecidos.".to_owned())
            .and_then(|ferramenta| {
                let resultado = self.usar(ferramenta);
                // Sem argumentos nem motivo: podem trazer trechos do pedido.
                let fim = if resultado.is_ok() {
                    "feito"
                } else {
                    "não deu"
                };
                log::info!("{}: {fim}", chamada.nome);
                resultado
            });
        Retorno {
            id: chamada.id,
            nome: chamada.nome,
            resultado,
        }
    }

    fn usar(&mut self, ferramenta: Ferramenta) -> Result<String, String> {
        match ferramenta {
            Ferramenta::AbrirApp { nome } => self.abrir(&nome),
            Ferramenta::NovoDocumento {} => {
                let app = self.janela()?;
                self.mostrar(Alvo::NovoDocumento(app));
                self.sistema.novo_documento(app)?;
                Ok("Documento em branco pronto.".into())
            }
            Ferramenta::EscreverTexto { texto } => {
                if texto.is_empty() || texto.chars().count() > LIMITE_DE_TEXTO {
                    return Err(format!(
                        "O texto precisa ter de 1 a {LIMITE_DE_TEXTO} letras."
                    ));
                }
                let app = self.janela()?;
                self.mostrar(Alvo::Escrever(app));
                self.sistema.escrever(app, &texto)?;
                Ok("Texto escrito e conferido.".into())
            }
            Ferramenta::LerJanela {} => {
                let elementos = self.sistema.ler_janela(self.janela()?)?;
                Ok(json!({ "conteudo_da_janela": descrever(&elementos) }).to_string())
            }
        }
    }

    fn abrir(&mut self, nome: &str) -> Result<String, String> {
        travas::conferir_app(nome, "")?;
        let instalado = self.sistema.achar_app(nome)?;
        travas::conferir_app(&instalado.nome, &instalado.identificador)?;
        self.mostrar(Alvo::Abrir(&instalado));
        let app = self.sistema.abrir_app(&instalado)?;
        let aviso = format!("{} está aberto.", app.nome);
        self.alvo = Some(app);
        Ok(aviso)
    }

    fn mostrar(&self, alvo: Alvo) {
        (self.apontar)(self.sistema.onde(alvo));
    }

    fn janela(&self) -> Result<&App, String> {
        let app = self
            .alvo
            .as_ref()
            .ok_or("Nenhum app aberto. Use abrir_app antes.")?;
        travas::conferir_janela(app)?;
        Ok(app)
    }
}

fn descrever(elementos: &[Elemento]) -> String {
    let mut texto = String::new();
    for elemento in elementos {
        let linha = descrever_um(elemento);
        if texto.len() + linha.len() > LIMITE_DA_JANELA {
            texto.push_str("(cortado: há mais conteúdo)\n");
            break;
        }
        texto.push_str(&linha);
    }
    texto
}

fn descrever_um(Elemento { papel, nome, valor }: &Elemento) -> String {
    let papel = match papel {
        Papel::Titulo => "título",
        Papel::Texto => "texto",
        Papel::Campo => "campo",
        Papel::Botao => "botão",
        Papel::Link => "link",
        Papel::Opcao => "opção",
        Papel::Menu => "menu",
    };
    let limpar = |texto: &str| {
        let curto: String = texto.chars().take(LIMITE_POR_ELEMENTO).collect();
        travas::ocultar_segredos(&curto)
    };
    let valor = if travas::campo_sigiloso(nome) {
        String::new()
    } else {
        limpar(valor)
    };
    match (limpar(nome), valor) {
        (nome, valor) if valor.is_empty() => format!("{papel}: {nome}\n"),
        (nome, valor) if nome.is_empty() => format!("{papel}: {valor}\n"),
        (nome, valor) => format!("{papel}: {nome} = {valor}\n"),
    }
}

#[cfg(test)]
#[path = "ferramentas_testes.rs"]
pub mod testes;
