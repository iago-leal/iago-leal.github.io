//! Molde do cartão de projeto: toda `article.cartao` tem as mesmas cinco partes, na mesma
//! ordem, para que o CSS (subgrid) as alinhe entre vizinhos.

use scraper::{ElementRef, Html, Selector};

/// As partes do cartão, na ordem: elemento e classe exigida (vazia quando não há).
pub const PARTES: [(&str, &str); 5] = [
    ("h3", ""),
    ("p", "resumo"),
    ("ul", "etiquetas"),
    ("p", "pilha"),
    ("p", "ligacao"),
];

/// Pílulas aceitas, na ordem em que aparecem: a situação, o código e, por último, a IA.
/// «Em produção» não é pílula: a seção `#projetos` já diz isso, e lá a situação é opcional,
/// usada só quando acrescenta algo («Em uso»). Fora dela, a situação é obrigatória.
const SITUACOES: [&str; 4] = ["Em uso", "Em testes", "Em desenvolvimento", "Protótipo"];
const CODIGOS: [&str; 2] = ["Código privado", "Código aberto"];
const IA: &str = "IA embarcada";

/// Confere todos os cartões de um documento e devolve as falhas; vazio quando está tudo certo.
///
/// # Panics
///
/// Só se um dos seletores fixos deste módulo for inválido, o que os testes já descartam.
#[must_use]
pub fn conferir(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let cartoes = Selector::parse("article.cartao").expect("seletor fixo");
    let mut falhas = Vec::new();
    for cartao in doc.select(&cartoes) {
        let titulo = cartao
            .select(&Selector::parse("h3").expect("seletor fixo"))
            .next()
            .map_or_else(|| "(sem título)".to_owned(), |h| h.text().collect());
        conferir_partes(cartao, &titulo, &mut falhas);
        conferir_pilulas(cartao, &titulo, &mut falhas);
    }
    falhas
}

/// Confere os números do topo (qualquer elemento com `data-conta`) contra os cartões da seção «Em produção»:
/// `em-producao` conta os cartões, e `ia-em-producao` os que têm a pílula de IA.
///
/// # Panics
///
/// Só se um dos seletores fixos deste módulo for inválido, o que os testes já descartam.
#[must_use]
pub fn conferir_numeros(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let sel = |css: &str| Selector::parse(css).expect("seletor fixo");
    let cartoes: Vec<ElementRef<'_>> = doc.select(&sel("#projetos article.cartao")).collect();
    let com_ia = cartoes
        .iter()
        .filter(|c| c.select(&sel(".etiqueta-ia")).next().is_some())
        .count();
    let mut falhas = Vec::new();
    for dd in doc.select(&sel("[data-conta]")) {
        let conta = dd.value().attr("data-conta").unwrap_or_default();
        let esperado = match conta {
            "em-producao" => cartoes.len(),
            "ia-em-producao" => com_ia,
            outro => {
                falhas.push(format!("contagem desconhecida: data-conta=\"{outro}\""));
                continue;
            }
        };
        let escrito: String = dd.text().collect();
        if escrito.trim() != esperado.to_string() {
            falhas.push(format!(
                "o topo diz {} em «{conta}», mas os cartões somam {esperado}",
                escrito.trim()
            ));
        }
    }
    falhas
}

fn conferir_partes(cartao: ElementRef<'_>, titulo: &str, falhas: &mut Vec<String>) {
    let filhos: Vec<ElementRef<'_>> = cartao.children().filter_map(ElementRef::wrap).collect();
    let achado: Vec<String> = filhos.iter().map(|f| descrever(*f)).collect();
    let esperado: Vec<String> = PARTES
        .iter()
        .map(|(tag, classe)| {
            if classe.is_empty() {
                (*tag).to_owned()
            } else {
                format!("{tag}.{classe}")
            }
        })
        .collect();
    if achado != esperado {
        falhas.push(format!(
            "cartão «{titulo}» fora do molde: esperado {esperado:?}, achado {achado:?}"
        ));
    }
}

fn conferir_pilulas(cartao: ElementRef<'_>, titulo: &str, falhas: &mut Vec<String>) {
    let seletor = Selector::parse("ul.etiquetas > li").expect("seletor fixo");
    let pilulas: Vec<String> = cartao
        .select(&seletor)
        .map(|li| li.text().collect::<String>().trim().to_owned())
        .collect();
    let em_producao = cartao
        .ancestors()
        .filter_map(ElementRef::wrap)
        .any(|a| a.value().id() == Some("projetos"));
    let situacao = |s: &String| SITUACOES.contains(&s.as_str());
    let codigo = |c: &String| CODIGOS.contains(&c.as_str());
    let valido = match pilulas.as_slice() {
        [c] => em_producao && codigo(c),
        [c, ia] if ia == IA => em_producao && codigo(c),
        [s, c] => situacao(s) && codigo(c),
        [s, c, ia] => situacao(s) && codigo(c) && ia == IA,
        _ => false,
    };
    if !valido {
        falhas.push(format!(
            "cartão «{titulo}»: pílulas devem ser situação (opcional em «Em produção»), código e, se houver, «{IA}»; achadas {pilulas:?}"
        ));
    }
}

fn descrever(e: ElementRef<'_>) -> String {
    let tag = e.value().name();
    match e.value().classes().next() {
        Some(classe) => format!("{tag}.{classe}"),
        None => tag.to_owned(),
    }
}

#[cfg(test)]
mod testes {
    use super::conferir;

    fn cartao(meio: &str, pilulas: &str) -> String {
        format!(
            r#"<article class="cartao"><h3>T</h3>{meio}<ul class="etiquetas">{pilulas}</ul>
            <p class="pilha">Rust</p><p class="ligacao">x</p></article>"#
        )
    }

    const PILULAS: &str = "<li>Em uso</li><li>Código aberto</li><li>IA embarcada</li>";

    #[test]
    fn numero_desatualizado_e_recusado() {
        let html = format!(
            r#"<dl><dd data-conta="em-producao">2</dd></dl><section id="projetos">{}</section>"#,
            cartao(r#"<p class="resumo">R</p>"#, PILULAS)
        );
        assert!(
            super::conferir_numeros(&html)
                .iter()
                .any(|f| f.contains("somam 1"))
        );
    }

    #[test]
    fn cartao_no_molde_passa() {
        let html = cartao(r#"<p class="resumo">R</p>"#, PILULAS);
        assert_eq!(conferir(&html), Vec::<String>::new());
    }

    #[test]
    fn parte_faltando_e_recusada() {
        let html = cartao("", PILULAS);
        assert!(conferir(&html).iter().any(|f| f.contains("fora do molde")));
    }

    #[test]
    fn pilula_fora_de_ordem_e_recusada() {
        let html = cartao(
            r#"<p class="resumo">R</p>"#,
            "<li>IA embarcada</li><li>Em uso</li><li>Código aberto</li>",
        );
        assert!(conferir(&html).iter().any(|f| f.contains("pílulas")));
    }

    #[test]
    fn situacao_e_opcional_so_em_producao() {
        let sem = cartao(r#"<p class="resumo">R</p>"#, "<li>Código privado</li>");
        assert!(conferir(&format!(r#"<section id="projetos">{sem}</section>"#)).is_empty());
        assert!(!conferir(&format!(r#"<section id="outros">{sem}</section>"#)).is_empty());
    }

    #[test]
    fn pilula_em_producao_e_recusada() {
        let html = cartao(
            r#"<p class="resumo">R</p>"#,
            "<li>Em produção</li><li>Código privado</li>",
        );
        assert!(!conferir(&html).is_empty());
    }
}
