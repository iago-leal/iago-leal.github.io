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

/// Pílulas aceitas, nesta ordem e todas opcionais: a situação, «Saúde», «Código aberto» e a IA.
/// Só vira pílula o que distingue um cartão: «Código privado» é a regra e se diz uma vez, na
/// introdução. Em `#projetos` a seção já diz «Em produção», e ali não há pílula de situação;
/// fora dela, a situação é obrigatória.
const SITUACOES: [&str; 4] = [
    "Em produção",
    "Em testes",
    "Em desenvolvimento",
    "Protótipo",
];
const SAUDE: &str = "Saúde";
const ABERTO: &str = "Código aberto";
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
    let mut resto = pilulas.as_slice();
    let tem_situacao = resto
        .first()
        .is_some_and(|p| SITUACOES.contains(&p.as_str()));
    if tem_situacao {
        resto = &resto[1..];
    }
    if resto.first().is_some_and(|p| p == SAUDE) {
        resto = &resto[1..];
    }
    if resto.first().is_some_and(|p| p == ABERTO) {
        resto = &resto[1..];
    }
    if resto.first().is_some_and(|p| p == IA) {
        resto = &resto[1..];
    }
    let valido = resto.is_empty() && tem_situacao != em_producao;
    if !valido {
        falhas.push(format!(
            "cartão «{titulo}»: pílulas devem ser situação (só fora de «Em produção»), «{SAUDE}», «{ABERTO}» e «{IA}», nessa ordem; achadas {pilulas:?}"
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

    fn cartao(pilulas: &str) -> String {
        format!(
            r#"<article class="cartao"><h3>T</h3><p class="resumo">R</p><ul class="etiquetas">{pilulas}</ul>
            <p class="pilha">Rust</p><p class="ligacao">x</p></article>"#
        )
    }

    fn em(secao: &str, corpo: &str) -> String {
        format!(r#"<section id="{secao}">{corpo}</section>"#)
    }

    #[test]
    fn numero_desatualizado_e_recusado() {
        let html = format!(
            r#"<p><data data-conta="em-producao">2</data></p>{}"#,
            em("projetos", &cartao("<li>IA embarcada</li>"))
        );
        assert!(
            super::conferir_numeros(&html)
                .iter()
                .any(|f| f.contains("somam 1"))
        );
    }

    #[test]
    fn cartao_no_molde_passa() {
        let html = em(
            "projetos",
            &cartao("<li>Código aberto</li><li>IA embarcada</li>"),
        );
        assert!(conferir(&html).is_empty());
    }

    #[test]
    fn cartao_sem_pilulas_em_producao_passa() {
        assert!(conferir(&em("projetos", &cartao(""))).is_empty());
    }

    #[test]
    fn parte_faltando_e_recusada() {
        let html = em(
            "projetos",
            r#"<article class="cartao"><h3>T</h3><ul class="etiquetas"></ul>
            <p class="pilha">Rust</p><p class="ligacao">x</p></article>"#,
        );
        assert!(!conferir(&html).is_empty());
    }

    #[test]
    fn pilula_fora_de_ordem_e_recusada() {
        let html = em("outros", &cartao("<li>IA embarcada</li><li>Protótipo</li>"));
        assert!(!conferir(&html).is_empty());
    }

    #[test]
    fn situacao_so_fora_de_em_producao() {
        let com = cartao("<li>Protótipo</li>");
        assert!(conferir(&em("outros", &com)).is_empty());
        assert!(!conferir(&em("projetos", &com)).is_empty());
        assert!(!conferir(&em("outros", &cartao(""))).is_empty());
    }

    #[test]
    fn saude_vem_antes_do_codigo() {
        let certo = cartao("<li>Saúde</li><li>Código aberto</li><li>IA embarcada</li>");
        assert!(conferir(&em("projetos", &certo)).is_empty());
        let errado = cartao("<li>Código aberto</li><li>Saúde</li>");
        assert!(!conferir(&em("projetos", &errado)).is_empty());
    }

    #[test]
    fn codigo_privado_nao_e_pilula() {
        let html = em("projetos", &cartao("<li>Código privado</li>"));
        assert!(!conferir(&html).is_empty());
    }
}
