//! Comparação de nomes sem depender de acento, maiúscula ou pontuação.

/// "Itaú-Unibanco " vira "itau unibanco".
pub fn normalizar(texto: &str) -> String {
    let simples: String = texto
        .to_lowercase()
        .chars()
        .filter(|letra| !eh_acento_solto(*letra))
        .map(|letra| match sem_acento(letra) {
            letra if letra.is_alphanumeric() => letra,
            _ => ' ',
        })
        .collect();
    simples.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Procura palavras inteiras: "wise" não aparece em "otherwise".
pub fn contem_palavras(texto_normalizado: &str, palavras: &str) -> bool {
    format!(" {texto_normalizado} ").contains(&format!(" {palavras} "))
}

/// O macOS pode guardar "ú" como "u" seguido de um acento separado.
fn eh_acento_solto(letra: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&letra)
}

fn sem_acento(letra: char) -> char {
    match letra {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        outra => outra,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ignora_acento_maiuscula_e_pontuacao() {
        assert_eq!(normalizar(" Itaú-Unibanco "), "itau unibanco");
        assert_eq!(normalizar("Itau\u{301}"), "itau");
    }

    #[test]
    fn so_aceita_palavras_inteiras() {
        assert!(contem_palavras("banco inter", "inter"));
        assert!(!contem_palavras("otherwise", "wise"));
    }
}
