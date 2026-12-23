//! Transforma eventos brutos do Claude Code em frases humanas e seguras.
//!
//! O evento bruto entra aqui e morre aqui. Só saem frases prontas, nomes de
//! arquivo e nomes de projeto: nunca comandos, conteúdo, caminhos ou respostas.

mod comando;

use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::Path;

use serde::{Deserialize, Serialize};

const NOME_MAXIMO: usize = 26;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Icone {
    Ler,
    Editar,
    Rodar,
    Buscar,
    Web,
    Pensar,
    Ajudante,
    Atencao,
    Pronto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    Pensando,
    Acao,
    Concluiu,
    Atencao,
    Fim,
    Interrompeu,
    Encerrou,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Novidade {
    pub tipo: Tipo,
    pub frase: String,
    pub icone: Icone,
    pub projeto: String,
    pub fonte: String,
    pub sessao: String,
    pub grupo: u64,
}

/// Só os campos que usamos. O resto do evento é descartado na leitura.
#[derive(Deserialize)]
struct Bruto {
    hook_event_name: String,
    #[serde(default)]
    session_id: String,
    agent_id: Option<String>,
    cwd: Option<String>,
    tool_name: Option<String>,
    #[serde(default)]
    tool_input: Entrada,
    notification_type: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Entrada {
    file_path: Option<String>,
    notebook_path: Option<String>,
    command: Option<String>,
}

/// Ações iguais e seguidas sobre arquivos, contadas juntas.
struct Sequencia {
    icone: Icone,
    arquivos: HashSet<u64>,
    grupo: u64,
}

#[derive(Default)]
pub struct Tradutor {
    sequencias: HashMap<String, Sequencia>,
    ultimo_grupo: u64,
}

impl Tradutor {
    pub fn traduzir(&mut self, corpo: &[u8]) -> Option<Novidade> {
        let bruto: Bruto = serde_json::from_slice(corpo).ok()?;
        let sessao = resumo_opaco(&bruto.session_id);
        let fonte = match &bruto.agent_id {
            Some(ajudante) => format!("{sessao}/{}", resumo_opaco(ajudante)),
            None => sessao.clone(),
        };
        let (tipo, icone, frase, grupo) = self.interpretar(&bruto, &fonte)?;
        Some(Novidade {
            tipo,
            frase,
            icone,
            projeto: bruto.cwd.as_deref().map(nome_curto).unwrap_or_default(),
            fonte,
            sessao,
            grupo,
        })
    }

    fn interpretar(&mut self, bruto: &Bruto, fonte: &str) -> Option<(Tipo, Icone, String, u64)> {
        let (tipo, icone, frase) = match bruto.hook_event_name.as_str() {
            "PreToolUse" => return self.ferramenta(bruto, fonte),
            "PostToolUse" | "PostToolUseFailure" => (Tipo::Concluiu, Icone::Pensar, ""),
            "PermissionRequest" | "Elicitation" => PRECISO_DE_VOCE,
            "Notification" => aviso(bruto.notification_type.as_deref()?)?,
            "UserPromptSubmit" => (Tipo::Pensando, Icone::Pensar, "Pensando"),
            "Stop" => (Tipo::Fim, Icone::Pronto, "Terminei"),
            "StopFailure" => (Tipo::Atencao, Icone::Atencao, "Parei por um erro"),
            "Interrupt" => (Tipo::Interrompeu, Icone::Pronto, ""),
            "SessionEnd" => (Tipo::Encerrou, Icone::Pronto, ""),
            _ => return None,
        };
        if tipo != Tipo::Concluiu {
            self.sequencias.remove(fonte);
        }
        Some((tipo, icone, frase.to_owned(), self.novo_grupo()))
    }

    fn ferramenta(&mut self, bruto: &Bruto, fonte: &str) -> Option<(Tipo, Icone, String, u64)> {
        let nome = bruto.tool_name.as_deref()?;
        let entrada = &bruto.tool_input;
        let arquivo = entrada
            .file_path
            .as_deref()
            .or(entrada.notebook_path.as_deref());
        let (icone, frase) = match (nome, arquivo) {
            ("Read" | "NotebookRead", Some(arquivo)) => {
                return Some(self.arquivo(fonte, Icone::Ler, "Lendo", arquivo));
            }
            ("Edit" | "Write" | "MultiEdit" | "NotebookEdit", Some(arquivo)) => {
                return Some(self.arquivo(fonte, Icone::Editar, "Editando", arquivo));
            }
            ("AskUserQuestion" | "ExitPlanMode", _) => {
                let (tipo, icone, frase) = PRECISO_DE_VOCE;
                return Some((tipo, icone, frase.to_owned(), self.novo_grupo()));
            }
            ("Bash" | "PowerShell" | "Monitor", _) => {
                comando::descrever(entrada.command.as_deref().unwrap_or_default())
            }
            ("Read" | "NotebookRead", None) => (Icone::Ler, "Lendo um arquivo"),
            ("Edit" | "Write" | "MultiEdit" | "NotebookEdit", None) => {
                (Icone::Editar, "Editando um arquivo")
            }
            ("Glob" | "Grep" | "LSP", _) => (Icone::Buscar, "Procurando no projeto"),
            ("ToolSearch", _) => (Icone::Buscar, "Escolhendo ferramentas"),
            ("WebFetch", _) => (Icone::Web, "Lendo uma página"),
            ("WebSearch", _) => (Icone::Web, "Pesquisando na web"),
            ("Agent" | "Task" | "SendMessage", _) => (Icone::Ajudante, "Chamando um ajudante"),
            ("Skill", _) => (Icone::Pensar, "Consultando um guia"),
            (nome, _) if nome.starts_with("Task") || nome.starts_with("Todo") => {
                (Icone::Pensar, "Organizando as tarefas")
            }
            (nome, _) if nome.starts_with("mcp__") => (Icone::Web, "Usando uma ferramenta externa"),
            _ => (Icone::Pensar, "Trabalhando"),
        };
        self.sequencias.remove(fonte);
        Some((Tipo::Acao, icone, frase.to_owned(), self.novo_grupo()))
    }

    /// "Editando main.ts" ou, em sequência, "Editando 3 arquivos".
    fn arquivo(
        &mut self,
        fonte: &str,
        icone: Icone,
        verbo: &str,
        caminho: &str,
    ) -> (Tipo, Icone, String, u64) {
        let continua = self
            .sequencias
            .get(fonte)
            .is_some_and(|sequencia| sequencia.icone == icone);
        if !continua {
            let grupo = self.novo_grupo();
            let nova = Sequencia {
                icone,
                arquivos: HashSet::new(),
                grupo,
            };
            self.sequencias.insert(fonte.to_owned(), nova);
        }
        let sequencia = self
            .sequencias
            .get_mut(fonte)
            .expect("a sequência acabou de ser garantida");
        sequencia.arquivos.insert(resumir(caminho));
        let frase = match sequencia.arquivos.len() {
            1 => format!("{verbo} {}", nome_curto(caminho)),
            total => format!("{verbo} {total} arquivos"),
        };
        (Tipo::Acao, icone, frase, sequencia.grupo)
    }

    fn novo_grupo(&mut self) -> u64 {
        self.ultimo_grupo += 1;
        self.ultimo_grupo
    }
}

const PRECISO_DE_VOCE: (Tipo, Icone, &str) = (Tipo::Atencao, Icone::Atencao, "Preciso de você");

fn aviso(tipo: &str) -> Option<(Tipo, Icone, &'static str)> {
    matches!(
        tipo,
        "permission_prompt" | "elicitation_dialog" | "elicitation_url_dialog" | "agent_needs_input"
    )
    .then_some(PRECISO_DE_VOCE)
}

/// Só o último pedaço do caminho, sem caracteres de controle e com tamanho limitado.
fn nome_curto(caminho: &str) -> String {
    let nome = Path::new(caminho)
        .file_name()
        .map(|nome| nome.to_string_lossy())
        .unwrap_or_default();
    let letras: Vec<char> = nome.chars().filter(|letra| !letra.is_control()).collect();
    if letras.len() <= NOME_MAXIMO {
        return letras.into_iter().collect();
    }
    let metade = (NOME_MAXIMO - 1) / 2;
    let comeco: String = letras[..metade].iter().collect();
    let fim: String = letras[letras.len() - metade..].iter().collect();
    format!("{comeco}…{fim}")
}

fn resumir(texto: &str) -> u64 {
    let mut resumo = DefaultHasher::new();
    texto.hash(&mut resumo);
    resumo.finish()
}

fn resumo_opaco(texto: &str) -> String {
    format!("{:x}", resumir(texto))
}

#[cfg(test)]
mod testes;
