//! Descobre a intenção de um comando sem nunca devolver o texto dele.

use super::Icone;

/// Prefixos que só embrulham o comando de verdade.
const EMBRULHOS: [&str; 8] = [
    "sudo", "env", "time", "nohup", "npx", "bunx", "command", "exec",
];
const GERENCIADORES: [&str; 5] = ["npm", "pnpm", "yarn", "bun", "deno"];

/// Escolhe a frase pela parte mais importante do comando.
pub fn descrever(comando: &str) -> (Icone, &'static str) {
    comando
        .split(['\n', ';', '|', '&'])
        .filter_map(|trecho| classificar(&palavras(trecho)))
        .min_by_key(|(prioridade, ..)| *prioridade)
        .map_or((Icone::Rodar, "Rodando um comando"), |(_, icone, frase)| {
            (icone, frase)
        })
}

fn palavras(trecho: &str) -> Vec<&str> {
    trecho
        .split_whitespace()
        .skip_while(|palavra| palavra.contains('=') || EMBRULHOS.contains(palavra))
        .collect()
}

type Classe = (u8, Icone, &'static str);

fn classificar(palavras: &[&str]) -> Option<Classe> {
    let programa = palavras.first()?.rsplit(['/', '\\']).next()?;
    let programa = programa.strip_suffix(".exe").unwrap_or(programa);
    let acao = palavras.get(1).copied().unwrap_or_default();
    if GERENCIADORES.contains(&programa) {
        return classificar_script(palavras);
    }
    Some(match (programa, acao) {
        ("cargo" | "go" | "swift" | "make" | "mvn" | "gradle" | "./gradlew", "test") => TESTES,
        ("vitest" | "jest" | "pytest" | "playwright" | "rspec" | "phpunit" | "mocha", _) => TESTES,
        ("cargo" | "go" | "swift" | "docker" | "vite" | "next" | "tauri", "build") => MONTAGEM,
        ("tsc" | "make" | "cmake" | "xcodebuild" | "webpack" | "gradle", _) => MONTAGEM,
        ("eslint" | "prettier" | "ruff" | "biome" | "rustfmt", _) => REVISAO,
        ("cargo", "clippy" | "fmt" | "check") => REVISAO,
        ("pip" | "pip3" | "brew" | "gem" | "uv", "install" | "add" | "sync") => INSTALACAO,
        ("cargo", "add" | "install") => INSTALACAO,
        ("git", "commit") => (2, Icone::Rodar, "Salvando uma versão"),
        ("git", "push") => (1, Icone::Rodar, "Enviando para o repositório"),
        ("git", "pull" | "fetch" | "clone") => (3, Icone::Rodar, "Baixando do repositório"),
        ("git", _) => (6, Icone::Buscar, "Olhando o histórico do projeto"),
        ("gh", _) => (4, Icone::Web, "Falando com o GitHub"),
        ("curl" | "wget", _) => (5, Icone::Web, "Falando com a internet"),
        ("grep" | "rg" | "find" | "fd" | "ag", _) => (7, Icone::Buscar, "Procurando no projeto"),
        ("ls" | "tree" | "cat" | "head" | "tail" | "wc" | "less", _) => {
            (8, Icone::Ler, "Olhando os arquivos")
        }
        _ => return None,
    })
}

fn classificar_script(palavras: &[&str]) -> Option<Classe> {
    let script = palavras[1..]
        .iter()
        .find(|palavra| !palavra.starts_with('-') && **palavra != "run")?;
    Some(match *script {
        nome if nome.starts_with("test") || nome.starts_with("vitest") => TESTES,
        nome if nome.starts_with("build") => MONTAGEM,
        nome if nome.starts_with("lint") || nome.starts_with("format") => REVISAO,
        "dev" | "start" | "serve" | "preview" => (4, Icone::Rodar, "Ligando o servidor"),
        "install" | "i" | "ci" | "add" => INSTALACAO,
        _ => return None,
    })
}

const TESTES: Classe = (0, Icone::Rodar, "Rodando os testes");
const MONTAGEM: Classe = (1, Icone::Rodar, "Montando o projeto");
const REVISAO: Classe = (3, Icone::Rodar, "Revisando o código");
const INSTALACAO: Classe = (2, Icone::Rodar, "Instalando pacotes");

#[cfg(test)]
mod testes {
    use super::*;

    fn frase(comando: &str) -> &'static str {
        descrever(comando).1
    }

    #[test]
    fn reconhece_as_intencoes_mais_comuns() {
        for (comando, esperado) in [
            ("npm test", "Rodando os testes"),
            (
                "cd app && CI=1 npx vitest run | tail -5",
                "Rodando os testes",
            ),
            ("cargo test --release", "Rodando os testes"),
            ("npm run build", "Montando o projeto"),
            ("pnpm -s run lint", "Revisando o código"),
            ("npm ci", "Instalando pacotes"),
            ("git add -A && git commit -m x", "Salvando uma versão"),
            ("rg TODO src", "Procurando no projeto"),
            ("/bin/ls -la", "Olhando os arquivos"),
        ] {
            assert_eq!(frase(comando), esperado, "{comando}");
        }
    }

    #[test]
    fn o_desconhecido_vira_frase_neutra() {
        for comando in [
            "",
            "   ",
            "./deploy --senha=abc123",
            "npm",
            "npm run xyz-segredo",
        ] {
            assert_eq!(frase(comando), "Rodando um comando");
        }
    }
}
