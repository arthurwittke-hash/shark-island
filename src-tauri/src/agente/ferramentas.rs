//! O que o modelo pode fazer. Se não está aqui, ele não consegue.

use serde::Deserialize;
use serde_json::{json, Value};

use super::acompanhante::{Acompanhante, Andamento, Pergunta};
use super::motor::{Chamada, Declaracao, Falha, Retorno};
use super::travas;
use crate::freio::Freio;
use crate::sistema::{Alvo, App, Elemento, Papel, Ponto, Sistema, NAVEGADOR};

/// O que o modelo lê muda um pouco de um sistema para o outro.
#[cfg(target_os = "macos")]
mod descricao {
    pub const APP: &str = "Nome do app, como 'Editor de Texto'";
    pub const ESCREVER: &str =
        "Escreve no ponto do cursor do app atual. Não apaga nada e não aperta Enter.";
    pub const FORMULARIO: &str =
        "Abre no Safari o formulário de teste do Shark Island, a única página \
         que você pode usar. Depois use preencher_campo.";
}
#[cfg(windows)]
mod descricao {
    pub const APP: &str = "Nome do app, como 'Bloco de Notas'";
    pub const ESCREVER: &str = "Escreve no campo vazio do app atual. Se já houver texto, ele \
                                recusa: use novo_documento antes. Não aperta Enter.";
    pub const FORMULARIO: &str =
        "Abre no Microsoft Edge o formulário de teste do Shark Island, a única página \
         que você pode usar. Depois use preencher_campo.";
}
const LIMITE_DE_TEXTO: usize = 5_000;
const LIMITE_POR_ELEMENTO: usize = 500;
const LIMITE_DO_CAMPO: usize = 500;
const LIMITE_DA_JANELA: usize = 6_000;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(tag = "nome", content = "argumentos", rename_all = "snake_case")]
enum Ferramenta {
    AbrirApp { nome: String },
    NovoDocumento {},
    EscreverTexto { texto: String },
    LerJanela {},
    ClicarBotao { nome: String },
    AbrirFormularioDeTeste {},
    PreencherCampo { campo: String, valor: String },
}

pub fn declaracoes() -> Vec<Declaracao> {
    let texto = |descricao: &str| json!({ "type": "string", "description": descricao });
    vec![
        Declaracao {
            nome: "abrir_app",
            descricao: "Abre um app do computador e passa a trabalhar nele.",
            parametros: objeto(json!({ "nome": texto(descricao::APP) })),
        },
        Declaracao {
            nome: "novo_documento",
            descricao: "Cria um documento em branco no app atual, como em Arquivo > Novo. \
                        Use antes de escrever, para não mexer em um documento que já existia.",
            parametros: objeto(json!({})),
        },
        Declaracao {
            nome: "escrever_texto",
            descricao: descricao::ESCREVER,
            parametros: objeto(json!({ "texto": texto("O texto exato a escrever") })),
        },
        Declaracao {
            nome: "ler_janela",
            descricao: "Lê o que está visível na janela do app atual. Use só se precisar.",
            parametros: objeto(json!({})),
        },
        Declaracao {
            nome: "clicar_botao",
            descricao: "Clica em um botão, link ou opção da janela do app atual. \
                        Use ler_janela antes, para saber o nome certo. \
                        O app pergunta à pessoa quando o clique pode ter consequência.",
            parametros: objeto(json!({ "nome": texto("O nome exato, como em ler_janela") })),
        },
        Declaracao {
            nome: "abrir_formulario_de_teste",
            descricao: descricao::FORMULARIO,
            parametros: objeto(json!({})),
        },
        Declaracao {
            nome: "preencher_campo",
            descricao: "Preenche um campo vazio pelo nome dele. Não envia nada. \
                        Use ler_janela para saber os nomes dos campos.",
            parametros: objeto(json!({
                "campo": texto("O nome do campo, como em ler_janela"),
                "valor": texto("O texto a colocar no campo"),
            })),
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

/// Por que uma ferramenta não terminou.
enum Obstaculo {
    /// O modelo fica sabendo e pode seguir de outro jeito.
    Contornavel(String),
    /// O pedido acaba aqui, sem perguntar nada ao modelo.
    Final(Falha),
}

impl From<String> for Obstaculo {
    fn from(motivo: String) -> Self {
        Self::Contornavel(motivo)
    }
}

impl From<Falha> for Obstaculo {
    fn from(falha: Falha) -> Self {
        Self::Final(falha)
    }
}

/// Executa as chamadas do modelo, sempre passando pelas travas.
pub struct Maos<'a> {
    sistema: &'a dyn Sistema,
    acompanhante: &'a dyn Acompanhante,
    freio: &'a Freio,
    /// Fixo durante o pedido: se a pessoa trocar de janela, o texto não vai parar em outro app.
    alvo: Option<App>,
}

impl<'a> Maos<'a> {
    pub fn novas(
        sistema: &'a dyn Sistema,
        acompanhante: &'a dyn Acompanhante,
        freio: &'a Freio,
    ) -> Self {
        Self {
            sistema,
            acompanhante,
            freio,
            alvo: sistema.app_em_uso(),
        }
    }

    /// O `Err` encerra o pedido: a pessoa parou ou disse Não.
    pub fn atender(&mut self, chamada: Chamada) -> Result<Retorno, Falha> {
        self.seguir()?;
        let pedido = json!({ "nome": chamada.nome, "argumentos": chamada.argumentos });
        let resultado = match serde_json::from_value(pedido) {
            Ok(ferramenta) => self.usar_e_anotar(&chamada.nome, ferramenta)?,
            Err(_) => Err("Ferramenta ou argumentos desconhecidos.".to_owned()),
        };
        Ok(Retorno {
            id: chamada.id,
            nome: chamada.nome,
            resultado,
        })
    }

    fn usar_e_anotar(
        &mut self,
        nome: &str,
        ferramenta: Ferramenta,
    ) -> Result<Result<String, String>, Falha> {
        let resultado = self.usar(ferramenta);
        // Sem argumentos nem motivo: podem trazer trechos do pedido.
        let fim = if resultado.is_ok() {
            "feito"
        } else {
            "não deu"
        };
        log::info!("{nome}: {fim}");
        // Parar interrompe as esperas, e a ferramenta falha por isso.
        self.seguir()?;
        match resultado {
            Ok(texto) => Ok(Ok(texto)),
            Err(Obstaculo::Contornavel(motivo)) => Ok(Err(motivo)),
            Err(Obstaculo::Final(falha)) => Err(falha),
        }
    }

    fn usar(&mut self, ferramenta: Ferramenta) -> Result<String, Obstaculo> {
        match ferramenta {
            Ferramenta::AbrirApp { nome } => self.abrir(&nome),
            Ferramenta::NovoDocumento {} => {
                let app = self.janela()?;
                self.contar("Criando um documento", &app.nome, "editar");
                self.mostrar(self.sistema.onde(Alvo::NovoDocumento(app)))?;
                self.sistema.novo_documento(app)?;
                Ok("Documento em branco pronto.".into())
            }
            Ferramenta::EscreverTexto { texto } => self.escrever(&texto),
            Ferramenta::LerJanela {} => {
                let app = self.campos()?;
                self.contar("Lendo a janela", &app.nome, "ler");
                let elementos = self.sistema.ler_janela(app)?;
                Ok(json!({ "conteudo_da_janela": descrever(&elementos) }).to_string())
            }
            Ferramenta::ClicarBotao { nome } => self.clicar(&nome),
            Ferramenta::AbrirFormularioDeTeste {} => self.abrir_formulario(),
            Ferramenta::PreencherCampo { campo, valor } => self.preencher(&campo, &valor),
        }
    }

    fn abrir(&mut self, nome: &str) -> Result<String, Obstaculo> {
        travas::conferir_app(nome, "")?;
        let instalado = self.sistema.achar_app(nome)?;
        travas::conferir_app(&instalado.nome, &instalado.identificador)?;
        self.contar(&format!("Abrindo {}", instalado.nome), "", "ajudante");
        self.mostrar(self.sistema.onde(Alvo::Abrir(&instalado)))?;
        let app = self.sistema.abrir_app(&instalado)?;
        let aviso = format!("{} está aberto.", app.nome);
        self.alvo = Some(app);
        Ok(aviso)
    }

    fn escrever(&self, texto: &str) -> Result<String, Obstaculo> {
        if texto.is_empty() || texto.chars().count() > LIMITE_DE_TEXTO {
            return Err(format!("O texto precisa ter de 1 a {LIMITE_DE_TEXTO} letras.").into());
        }
        let app = self.janela()?;
        self.contar("Escrevendo o texto", &app.nome, "editar");
        self.mostrar(self.sistema.onde(Alvo::Escrever(app)))?;
        self.sistema.escrever(app, texto)?;
        Ok("Texto escrito e conferido.".into())
    }

    fn abrir_formulario(&mut self) -> Result<String, Obstaculo> {
        self.contar("Abrindo o formulário de teste", NAVEGADOR, "web");
        self.mostrar(None)?;
        self.alvo = Some(self.sistema.abrir_formulario()?);
        Ok(format!("Formulário de teste aberto no {NAVEGADOR}."))
    }

    fn preencher(&self, nome: &str, valor: &str) -> Result<String, Obstaculo> {
        if valor.is_empty() || valor.chars().count() > LIMITE_DO_CAMPO {
            return Err(format!("O valor precisa ter de 1 a {LIMITE_DO_CAMPO} letras.").into());
        }
        if travas::campo_sigiloso(nome) {
            return Err("Bloqueado: não preencho senhas nem códigos."
                .to_owned()
                .into());
        }
        let app = self.campos()?;
        let campo = self.sistema.achar_campo(app, nome)?;
        self.contar(&format!("Preenchendo “{nome}”"), &app.nome, "editar");
        self.mostrar(campo.onde())?;
        campo.preencher(valor, self.freio)?;
        Ok("Campo preenchido e conferido. Nada foi enviado.".into())
    }

    fn clicar(&self, nome: &str) -> Result<String, Obstaculo> {
        let app = self.campos()?;
        let botao = self.sistema.achar_botao(app, nome)?;
        let nome = botao.nome();
        self.contar(&format!("Clicando em “{nome}”"), &app.nome, "ajudante");
        self.mostrar(botao.onde())?;
        if travas::precisa_perguntar(botao.papel(), nome) {
            let pergunta = Pergunta::sobre(botao.as_ref(), &app.nome);
            self.acompanhante.confirmar(pergunta)?;
            self.seguir()?;
        }
        botao.clicar()?;
        Ok("Clique feito. Use ler_janela se precisar saber o que mudou.".into())
    }

    fn contar(&self, frase: &str, detalhe: &str, icone: &'static str) {
        self.acompanhante.andar(Andamento {
            frase: frase.to_owned(),
            detalhe: detalhe.to_owned(),
            icone,
        });
    }

    /// O cursor vai na frente. Parar no caminho impede a ação.
    fn mostrar(&self, onde: Option<Ponto>) -> Result<(), Falha> {
        self.acompanhante.apontar(onde);
        self.seguir()
    }

    fn seguir(&self) -> Result<(), Falha> {
        if self.freio.puxado() {
            return Err(Falha::Parado);
        }
        Ok(())
    }

    fn aberto(&self) -> Result<&App, String> {
        let app = self.alvo.as_ref();
        Ok(app.ok_or("Nenhum app aberto. Use abrir_app antes.")?)
    }

    fn janela(&self) -> Result<&App, String> {
        let app = self.aberto()?;
        travas::conferir_janela(app)?;
        Ok(app)
    }

    /// Como `janela`, mas aceita o navegador do sistema, onde só o formulário de teste existe para o app.
    fn campos(&self) -> Result<&App, String> {
        let app = self.aberto()?;
        travas::conferir_formulario(app)?;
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
