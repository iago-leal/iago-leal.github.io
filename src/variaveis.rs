//! Regras das variáveis de CSS: toda cor nasce como variável em `:root`, e toda variável
//! usada existe.

use std::collections::BTreeSet;

/// Funções de cor que só podem aparecer na definição das variáveis, dentro de `:root`.
const FUNCOES_DE_COR: [&str; 10] = [
    "rgb(", "rgba(", "hsl(", "hsla(", "hwb(", "lab(", "lch(", "oklab(", "oklch(", "color(",
];

/// Uma declaração `propriedade: valor`, com o seletor do bloco em que está.
struct Declaracao {
    seletor: String,
    propriedade: String,
    valor: String,
}

/// Confere uma folha de estilo e devolve as falhas; vazio quando está tudo certo.
#[must_use]
pub fn conferir(nome: &str, css: &str) -> Vec<String> {
    let mut falhas = Vec::new();
    for d in declaracoes(css) {
        if d.seletor == ":root" {
            continue;
        }
        let valor = d.valor.to_ascii_lowercase();
        let tem_funcao = FUNCOES_DE_COR.iter().any(|f| valor.contains(f));
        if tem_funcao || tem_hexadecimal(&valor) {
            falhas.push(format!(
                "{nome}: cor literal em «{} {{ {}: {} }}»: defina a cor como variável em :root",
                d.seletor, d.propriedade, d.valor
            ));
        }
    }
    falhas
}

/// Nomes das variáveis definidas (`--nome: ...`) numa folha.
#[must_use]
pub fn definidas(css: &str) -> BTreeSet<String> {
    declaracoes(css)
        .into_iter()
        .filter(|d| d.propriedade.starts_with("--"))
        .map(|d| d.propriedade)
        .collect()
}

/// Nomes das variáveis usadas (`var(--nome)`) numa folha.
#[must_use]
pub fn usadas(css: &str) -> BTreeSet<String> {
    let mut nomes = BTreeSet::new();
    let mut resto = css;
    while let Some(i) = resto.find("var(") {
        resto = &resto[i + 4..];
        let nome: String = resto
            .trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if nome.starts_with("--") {
            nomes.insert(nome);
        }
    }
    nomes
}

fn tem_hexadecimal(valor: &str) -> bool {
    valor.match_indices('#').any(|(i, _)| {
        let digitos = valor[i + 1..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .count();
        matches!(digitos, 3 | 4 | 6 | 8)
    })
}

/// Separa as declarações da folha, guardando o seletor do bloco mais interno.
/// Ignora comentários; at-rules como `@layer` e `@media` viram blocos sem declarações.
fn declaracoes(css: &str) -> Vec<Declaracao> {
    let css = sem_comentarios(css);
    let mut pilha: Vec<String> = Vec::new();
    let mut buffer = String::new();
    let mut saida = Vec::new();

    for c in css.chars() {
        match c {
            '{' => {
                pilha.push(buffer.trim().to_owned());
                buffer.clear();
            }
            ';' | '}' => {
                if let Some((propriedade, valor)) = buffer.split_once(':') {
                    let seletor = pilha.last().cloned().unwrap_or_default();
                    saida.push(Declaracao {
                        seletor,
                        propriedade: propriedade.trim().to_owned(),
                        valor: valor.trim().to_owned(),
                    });
                }
                buffer.clear();
                if c == '}' {
                    pilha.pop();
                }
            }
            _ => buffer.push(c),
        }
    }
    saida
}

fn sem_comentarios(css: &str) -> String {
    let mut saida = String::with_capacity(css.len());
    let mut resto = css;
    while let Some(inicio) = resto.find("/*") {
        saida.push_str(&resto[..inicio]);
        resto = resto[inicio + 2..]
            .find("*/")
            .map_or("", |fim| &resto[inicio + 2 + fim + 2..]);
    }
    saida.push_str(resto);
    saida
}

#[cfg(test)]
mod testes {
    use super::{conferir, definidas, usadas};

    #[test]
    fn cor_em_root_passa() {
        let css = ":root { --cor: light-dark(#fff, rgb(0 0 0)); } a { color: var(--cor); }";
        assert_eq!(conferir("t.css", css), Vec::<String>::new());
    }

    #[test]
    fn hexadecimal_fora_de_root_e_recusado() {
        let css = "@layer base { a { color: #0f6b5c; } }";
        assert_eq!(conferir("t.css", css).len(), 1);
    }

    #[test]
    fn funcao_de_cor_fora_de_root_e_recusada() {
        assert_eq!(
            conferir("t.css", "a { background: oklch(70% 0.1 200); }").len(),
            1
        );
    }

    #[test]
    fn seletor_de_id_nao_e_cor() {
        assert!(conferir("t.css", "#projetos { margin: 0; }").is_empty());
    }

    #[test]
    fn comentario_e_ignorado() {
        assert!(conferir("t.css", "/* #fff */ a { color: inherit; }").is_empty());
    }

    #[test]
    fn coleta_definidas_e_usadas() {
        let css = ":root { --a: 1px; --b: var(--a); } p { margin: var( --b ); }";
        assert_eq!(
            definidas(css).into_iter().collect::<Vec<_>>(),
            ["--a", "--b"]
        );
        assert_eq!(usadas(css).into_iter().collect::<Vec<_>>(), ["--a", "--b"]);
    }
}
