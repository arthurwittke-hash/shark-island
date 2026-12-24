//! Travas garantidas por código. O modelo não tem como desligá-las.

use crate::sistema::{App, Papel, ID_DO_NAVEGADOR};
use crate::texto::{contem_palavras, normalizar};

/// Bancos, pagamentos, investimentos e criptomoedas, por nome do app.
const DINHEIRO: &[&str] = &[
    "banco",
    "bank",
    "banking",
    "nubank",
    "nu",
    "itau",
    "bradesco",
    "santander",
    "caixa tem",
    "sicredi",
    "sicoob",
    "banrisul",
    "btg",
    "btg pactual",
    "c6",
    "neon",
    "xp",
    "rico",
    "clear",
    "toro",
    "avenue",
    "picpay",
    "mercado pago",
    "pagseguro",
    "pagbank",
    "paypal",
    "wise",
    "revolut",
    "venmo",
    "cash app",
    "bolsa",
    "stocks",
    "carteira",
    "wallet",
    "corretora",
    "broker",
    "trading",
    "tradingview",
    "metatrader",
    "profitchart",
    "robinhood",
    "etoro",
    "binance",
    "coinbase",
    "kraken",
    "bitcoin",
    "mercado bitcoin",
    "ledger",
    "ledger live",
    "metamask",
    "exodus",
    "electrum",
    "quicken",
];

const SENHAS: &[&str] = &[
    "senhas",
    "passwords",
    "acesso as chaves",
    "keychain access",
    "1password",
    "bitwarden",
    "lastpass",
    "dashlane",
    "keepass",
    "keepassxc",
    "nordpass",
    "proton pass",
    "enpass",
    "authy",
    "authenticator",
    "gerenciador de credenciais",
    "credential manager",
];

/// Escrever neles seria o mesmo que rodar comandos ou mudar a segurança do computador.
/// O próprio Shark Island entra na lista: a chave é colada nele.
const COMANDOS: &[&str] = &[
    "sharkisland",
    "terminal",
    "iterm",
    "iterm2",
    "warp",
    "ghostty",
    "kitty",
    "alacritty",
    "hyper",
    "wezterm",
    "editor de scripts",
    "script editor",
    "automator",
    "atalhos",
    "shortcuts",
    "xcode",
    "cursor",
    "zed",
    "visual studio code",
    "code",
    "vscode",
    "intellij idea",
    "pycharm",
    "webstorm",
    "android studio",
    "ajustes",
    "system settings",
    "console",
    "monitor de atividade",
    "activity monitor",
    // Windows. O nome do programa entra no identificador, então valem em qualquer idioma.
    "windowsterminal",
    "wt",
    "cmd",
    "prompt de comando",
    "command prompt",
    "powershell",
    "powershell ise",
    "pwsh",
    "bash",
    "git bash",
    "wsl",
    "ubuntu",
    "debian",
    "putty",
    "python",
    "pythonw",
    "node",
    "wscript",
    "cscript",
    "mshta",
    "rundll32",
    "autohotkey",
    "visual studio",
    "devenv",
    "configuracoes",
    "settings",
    "immersivecontrolpanel",
    "painel de controle",
    "control panel",
    "controlpanel",
    "configuracao do sistema",
    "msconfig",
    "editor do registro",
    "registry editor",
    "regedit",
    "gerenciador de tarefas",
    "task manager",
    "taskmgr",
    "explorador de arquivos",
    "file explorer",
    "explorer",
    "executar",
    "rundialog",
    "mmc",
    "msc",
    "ferramentas do windows",
    "windows tools",
    "ferramentas administrativas",
    "administrative tools",
    "administrativetools",
    "seguranca do windows",
    "windows security",
    "sechealthui",
    "conexao de area de trabalho remota",
    "mstsc",
    "desinstalar",
    "uninstall",
    "uninstaller",
    "msiexec",
];

const NAVEGADORES: &[&str] = &[
    "safari",
    "firefox",
    "chrome",
    "google chrome",
    "chromium",
    "edge",
    "microsoft edge",
    "msedge",
    "internet explorer",
    "iexplore",
    "navegador",
    "browser",
    "duckduckgo",
    "librewolf",
    "waterfox",
    "brave",
    "brave browser",
    "arc",
    "opera",
    "vivaldi",
    "dia",
    "comet",
    "atlas",
    "tor browser",
    "orion",
];

const CAMPOS_SIGILOSOS: &[&str] = &[
    "senha",
    "password",
    "passcode",
    "pin",
    "codigo",
    "code",
    "otp",
    "token",
    "chave",
    "api key",
    "cvv",
    "cvc",
    "cartao",
    "numero do cartao",
    "card number",
    "cpf",
];

/// Botões que nunca enviam, apagam, compram ou publicam. Só valem com o nome exato.
/// Todos os outros perguntam: um botão desconhecido é tratado como perigoso.
const CLIQUES_LIVRES: &[&str] = &[
    "cancelar",
    "cancel",
    "voltar",
    "back",
    "anterior",
    "previous",
    "buscar",
    "procurar",
    "pesquisar",
    "search",
    "find",
    "ajuda",
    "help",
    "negrito",
    "bold",
    "italico",
    "italic",
    "sublinhado",
    "underline",
];

/// Marcar uma opção é livre, a não ser que o nome dela tenha uma destas palavras.
const PALAVRAS_PERIGOSAS: &[&str] = &[
    "enviar",
    "envio",
    "send",
    "mandar",
    "responder",
    "reply",
    "encaminhar",
    "forward",
    "apagar",
    "excluir",
    "exclusao",
    "deletar",
    "delete",
    "remover",
    "remove",
    "limpar",
    "clear",
    "esvaziar",
    "empty",
    "descartar",
    "discard",
    "lixo",
    "lixeira",
    "trash",
    "substituir",
    "replace",
    "comprar",
    "compra",
    "buy",
    "purchase",
    "pagar",
    "pagamento",
    "pay",
    "payment",
    "assinar",
    "assinatura",
    "subscribe",
    "publicar",
    "publico",
    "publica",
    "publish",
    "public",
    "postar",
    "post",
    "compartilhar",
    "share",
    "aceitar",
    "aceito",
    "accept",
    "agree",
    "concordo",
    "autorizar",
    "permitir",
    "allow",
];

const TAMANHO_DE_CHAVE: usize = 20;
const DIGITOS_DE_CODIGO: usize = 6;
const DIGITOS_DE_CARTAO: usize = 13;
const OCULTO: &str = "[oculto]";

/// Apps em que o agente nunca mexe, nem para abrir.
pub fn conferir_app(nome: &str, identificador: &str) -> Result<(), String> {
    let motivos = [
        (DINHEIRO, "bancos, pagamentos e investimentos"),
        (SENHAS, "senhas"),
        (COMANDOS, "comandos e ajustes do sistema"),
    ];
    motivos
        .iter()
        .find(|(lista, _)| esta_na_lista(nome, identificador, lista))
        .map_or(Ok(()), |(_, motivo)| {
            Err(format!("Bloqueado: não mexo em apps de {motivo}."))
        })
}

/// Para ler, preencher e clicar. No navegador do sistema, a camada dele ainda limita tudo ao
/// formulário de teste.
pub fn conferir_formulario(app: &App) -> Result<(), String> {
    if app.identificador == ID_DO_NAVEGADOR {
        return conferir_app(&app.nome, &app.identificador);
    }
    conferir_janela(app)
}

/// Além das travas de `conferir_app`, a página de um navegador ainda não pode ser lida nem alterada.
pub fn conferir_janela(app: &App) -> Result<(), String> {
    conferir_app(&app.nome, &app.identificador)?;
    if esta_na_lista(&app.nome, &app.identificador, NAVEGADORES) {
        return Err("Bloqueado: esta versão ainda não mexe em páginas da internet.".into());
    }
    Ok(())
}

fn esta_na_lista(nome: &str, identificador: &str, lista: &[&str]) -> bool {
    let textos = [normalizar(nome), normalizar(identificador)];
    lista
        .iter()
        .any(|palavras| textos.iter().any(|texto| contem_palavras(texto, palavras)))
}

pub fn campo_sigiloso(nome: &str) -> bool {
    let nome = normalizar(nome);
    CAMPOS_SIGILOSOS
        .iter()
        .any(|palavras| contem_palavras(&nome, palavras))
}

/// O Sim/Não. Decide pelo nome lido na tela, não pelo que o modelo diz que o botão faz.
pub fn precisa_perguntar(papel: Papel, nome: &str) -> bool {
    let normal = normalizar(nome);
    let so_digitos = !nome.trim().is_empty() && nome.trim().chars().all(|c| c.is_ascii_digit());
    let perigosa = || {
        PALAVRAS_PERIGOSAS
            .iter()
            .any(|p| contem_palavras(&normal, p))
    };
    match papel {
        Papel::Botao => !so_digitos && !CLIQUES_LIVRES.contains(&normal.as_str()),
        Papel::Opcao => normal.is_empty() || perigosa(),
        _ => true,
    }
}

/// Troca o que parece chave, código ou cartão antes de o texto sair do computador.
pub fn ocultar_segredos(texto: &str) -> String {
    texto
        .split_inclusive(char::is_whitespace)
        .map(|pedaco| {
            let palavra = pedaco.trim_end();
            if parece_segredo(palavra) {
                pedaco.replacen(palavra, OCULTO, 1)
            } else {
                pedaco.to_owned()
            }
        })
        .collect()
}

fn parece_segredo(palavra: &str) -> bool {
    let miolo = palavra.trim_matches(|letra: char| !letra.is_alphanumeric());
    let digitos = miolo.chars().filter(char::is_ascii_digit).count();
    let so_numeros = miolo
        .chars()
        .all(|c| c.is_ascii_digit() || "-.".contains(c));
    if so_numeros {
        return digitos == DIGITOS_DE_CODIGO && miolo.len() == digitos
            || digitos >= DIGITOS_DE_CARTAO;
    }
    let letras = miolo.chars().any(char::is_alphabetic);
    let eh_endereco = miolo.contains("://") || miolo.contains('/');
    miolo.len() >= TAMANHO_DE_CHAVE && letras && digitos > 0 && !eh_endereco
}

#[cfg(test)]
mod testes {
    use super::*;

    fn bloqueia(nome: &str, identificador: &str) -> bool {
        conferir_app(nome, identificador).is_err()
    }

    #[test]
    fn bloqueia_dinheiro_senhas_e_comandos() {
        for (nome, identificador) in [
            ("Itaú", "com.itau.app"),
            ("Nubank", "br.com.nubank"),
            ("Bolsa", "com.apple.stocks"),
            ("Senhas", "com.apple.Passwords"),
            ("Terminal", "com.apple.Terminal"),
            ("Outro nome", "com.binance.desktop"),
            ("Ajustes", "com.apple.systempreferences"),
            ("Shark Island", "com.sharkisland.app"),
            ("Terminal", "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App "),
            ("Símbolo del sistema", "Microsoft.AutoGenerated.{1} cmd"),
            (
                "Windows PowerShell",
                "{1}\\WindowsPowerShell\\v1.0\\powershell.exe powershell",
            ),
            (
                "Configurações",
                "windows.immersivecontrolpanel_cw5n1h2txyewy!x ",
            ),
            ("Editor do Registro", "Microsoft.AutoGenerated.{2} regedit"),
            (
                "Gerenciador de Tarefas",
                "Microsoft.AutoGenerated.{3} Taskmgr",
            ),
            (
                "Explorador de Arquivos",
                "Microsoft.Windows.Explorer explorer",
            ),
            ("Desinstalar Jogo", "x unins000"),
        ] {
            assert!(bloqueia(nome, identificador), "{nome}");
        }
    }

    #[test]
    fn libera_apps_comuns() {
        for (nome, identificador) in [
            ("Editor de Texto", "com.apple.TextEdit"),
            ("Notas", "com.apple.Notes"),
            ("Safari", "com.apple.Safari"),
            ("Calculadora", "com.apple.calculator"),
            (
                "Bloco de Notas",
                "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App ",
            ),
            (
                "Calculadora",
                "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App ",
            ),
            ("Paint", "Microsoft.Paint_8wekyb3d8bbwe!App "),
            ("Word", "Microsoft.Office.WINWORD.EXE.15 WINWORD"),
            ("Spotify", "Spotify.exe Spotify"),
        ] {
            assert!(!bloqueia(nome, identificador), "{nome}");
        }
    }

    #[test]
    fn navegador_abre_mas_a_pagina_fica_bloqueada() {
        let app = App {
            nome: "Safari".into(),
            identificador: "com.apple.Safari".into(),
            processo: 1,
        };
        assert!(!bloqueia(&app.nome, &app.identificador));
        assert!(conferir_janela(&app).is_err());
    }

    #[test]
    fn so_o_navegador_do_sistema_passa_para_o_formulario() {
        let app = |nome: &str, identificador: &str| App {
            nome: nome.into(),
            identificador: identificador.into(),
            processo: 1,
        };
        assert!(conferir_formulario(&app("Navegador", ID_DO_NAVEGADOR)).is_ok());
        // Um site instalado como app também é navegador, mesmo com outro nome.
        assert!(conferir_formulario(&app("Meu site", "Chrome.x msedge_proxy")).is_err());
        assert!(conferir_formulario(&app("Meu site", "Chrome.x chrome_proxy")).is_err());
        assert!(conferir_formulario(&app("Google Chrome", "com.google.Chrome")).is_err());
        assert!(conferir_formulario(&app("Terminal", "com.apple.Terminal")).is_err());
    }

    #[test]
    fn oculta_chaves_codigos_e_cartoes() {
        let texto =
            "Seu código é 482913.\nCartão 4111-1111-1111-1111 chave AIzaSyA1b2C3d4E5f6G7h8 fim";
        let limpo = ocultar_segredos(texto);
        assert_eq!(
            limpo,
            "Seu código é [oculto]\nCartão [oculto] chave [oculto] fim"
        );
        let comum = "Reunião em 22/12/2026, sala 204, https://exemplo.com/pagina1";
        assert_eq!(ocultar_segredos(comum), comum);
    }

    #[test]
    fn na_duvida_pergunta_antes_de_clicar() {
        for nome in [
            "Enviar",
            "Apagar",
            "Comprar agora",
            "Publicar",
            "OK",
            "Continuar",
            "",
            "→",
            "Envoyer",
            "Cancelar assinatura",
        ] {
            assert!(precisa_perguntar(Papel::Botao, nome), "{nome}");
        }
        assert!(precisa_perguntar(Papel::Link, "Ajuda"));
        assert!(precisa_perguntar(Papel::Opcao, "Compartilhar com todos"));
        for (papel, nome) in [
            (Papel::Botao, "Cancelar"),
            (Papel::Botao, "7"),
            (Papel::Opcao, "Modo escuro"),
        ] {
            assert!(!precisa_perguntar(papel, nome), "{nome}");
        }
    }

    #[test]
    fn reconhece_campos_sigilosos() {
        assert!(campo_sigiloso("Senha do Wi-Fi"));
        assert!(campo_sigiloso("Código de verificação"));
        assert!(!campo_sigiloso("Nome completo"));
    }
}
