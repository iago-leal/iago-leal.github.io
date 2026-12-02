//! Regras de HTML semântico, pensadas para leitores de tela e para a indexação dos buscadores.

use scraper::{ElementRef, Html, Selector};

/// Confere um documento HTML e devolve as falhas encontradas; vazio quando está tudo certo.
#[must_use]
pub fn conferir(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let mut falhas = Vec::new();

    let lang = elementos(&doc, "html")
        .first()
        .and_then(|e| e.value().attr("lang"))
        .map(str::to_owned);
    if lang.as_deref() != Some("pt-BR") {
        falhas.push(format!(
            "<html> precisa de lang=\"pt-BR\" (achado: {lang:?})"
        ));
    }

    exatamente_um(&doc, "head > title", &mut falhas);
    exatamente_um(&doc, "head > meta[name=description]", &mut falhas);
    exatamente_um(&doc, "head > meta[name=viewport]", &mut falhas);
    exatamente_um(&doc, "h1", &mut falhas);
    exatamente_um(&doc, "main", &mut falhas);
    exatamente_um(&doc, "body > header", &mut falhas);
    exatamente_um(&doc, "body > footer", &mut falhas);

    for seletor in ["head > title", "head > meta[name=description]"] {
        for e in elementos(&doc, seletor) {
            let texto = e
                .value()
                .attr("content")
                .map_or_else(|| e.text().collect::<String>(), str::to_owned);
            if texto.trim().is_empty() {
                falhas.push(format!("{seletor} está vazio"));
            }
        }
    }

    for proibido in ["div", "span", "b", "i", "font", "center"] {
        let n = elementos(&doc, proibido).len();
        if n > 0 {
            falhas.push(format!(
                "<{proibido}> aparece {n} vez(es): use o elemento semântico que diz o que o conteúdo é"
            ));
        }
    }

    for script in elementos(&doc, "script") {
        if script.value().attr("type") != Some("application/ld+json") {
            falhas.push(
                "<script> só é aceito como dados estruturados (type=\"application/ld+json\"): \
                 a página não usa JavaScript"
                    .to_owned(),
            );
        }
    }

    if !elementos(&doc, "[style]").is_empty() {
        falhas.push("atributo style encontrado: o estilo vive nas folhas de CSS".to_owned());
    }

    for img in elementos(&doc, "img") {
        if img.value().attr("alt").is_none() {
            falhas.push("<img> sem alt".to_owned());
        }
    }

    for secao in elementos(&doc, "section, article, nav") {
        let rotulada = secao.value().attr("aria-label").is_some()
            || secao.value().attr("aria-labelledby").is_some();
        let tem_titulo = secao
            .select(&seletor("h1, h2, h3, h4, h5, h6"))
            .next()
            .is_some();
        if !rotulada && !tem_titulo {
            let nome = secao.value().name();
            falhas.push(format!("<{nome}> sem título nem aria-label"));
        }
    }

    conferir_niveis_de_titulo(&doc, &mut falhas);
    falhas
}

/// Os títulos descem um nível por vez: depois de um h2 vem h2 ou h3, nunca h4.
fn conferir_niveis_de_titulo(doc: &Html, falhas: &mut Vec<String>) {
    let mut anterior = 0u8;
    for titulo in elementos(doc, "h1, h2, h3, h4, h5, h6") {
        let nivel = titulo.value().name().as_bytes()[1] - b'0';
        if nivel > anterior + 1 {
            let texto: String = titulo.text().collect();
            falhas.push(format!(
                "título pula de h{anterior} para h{nivel}: «{}»",
                texto.trim()
            ));
        }
        anterior = nivel;
    }
}

fn exatamente_um(doc: &Html, css: &str, falhas: &mut Vec<String>) {
    let n = elementos(doc, css).len();
    if n != 1 {
        falhas.push(format!("esperado exatamente um {css}, achados {n}"));
    }
}

fn elementos<'a>(doc: &'a Html, css: &str) -> Vec<ElementRef<'a>> {
    doc.select(&seletor(css)).collect()
}

fn seletor(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|e| panic!("seletor inválido {css:?}: {e}"))
}

#[cfg(test)]
mod testes {
    use super::conferir;

    const BOM: &str = r#"<!doctype html><html lang="pt-BR"><head>
        <title>T</title><meta name="description" content="D">
        <meta name="viewport" content="width=device-width"></head>
        <body><header><nav aria-label="N"></nav></header>
        <main><h1>A</h1><section><h2>B</h2><article><h3>C</h3></article></section></main>
        <footer></footer></body></html>"#;

    #[test]
    fn documento_semantico_passa() {
        assert_eq!(conferir(BOM), Vec::<String>::new());
    }

    #[test]
    fn div_e_recusada() {
        let html = BOM.replace("<footer></footer>", "<footer><div></div></footer>");
        assert!(conferir(&html).iter().any(|f| f.contains("<div>")));
    }

    #[test]
    fn titulo_que_pula_nivel_e_recusado() {
        let html = BOM.replace("<h3>C</h3>", "<h4>C</h4>");
        assert!(conferir(&html).iter().any(|f| f.contains("h2 para h4")));
    }

    #[test]
    fn script_comum_e_recusado() {
        let html = BOM.replace("</head>", "<script>alert(1)</script></head>");
        assert!(conferir(&html).iter().any(|f| f.contains("<script>")));
    }

    #[test]
    fn lang_errado_e_recusado() {
        let html = BOM.replace("pt-BR", "en");
        assert!(conferir(&html).iter().any(|f| f.contains("lang")));
    }
}
