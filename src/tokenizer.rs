pub fn normalize(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect()
}

pub fn tokenize(text: &str) -> Vec<String> {
    normalize(text)
        .split_whitespace()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deve_normalizar_texto() {
        let texto = "Smartphone, CÂMERA! 4K";
        let resultado = normalize(texto);
        assert_eq!(resultado, "smartphone  câmera  4k");
    }

    #[test]
    fn deve_tokenizar_texto() {
        let texto = "Notebook Dell, 16GB RAM!";
        let tokens = tokenize(texto);

        assert_eq!(tokens, vec!["notebook", "dell", "16gb", "ram"]);
    }

    #[test]
    fn deve_retornar_vazio_para_texto_vazio() {
        let tokens = tokenize("");
        assert!(tokens.is_empty());
    }
}