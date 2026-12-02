# 0002 — Página em HTML e CSS puros; o Rust fica nas ferramentas

Data: 2026-12-02
Substitui, da decisão 0001, o uso do Iced e do WebAssembly e a checagem com o typos.

## Contexto

O Iced desenha a página inteira num `<canvas>`, e o texto não chega ao HTML: buscadores e
leitores de tela não o enxergam (consequência já anotada na 0001). Para um portfólio, ser
encontrado pelo Google é parte do propósito.

## Decisão

- A página passa a ser HTML e CSS escritos à mão, em `site/`, sem JavaScript. Sai o Iced, o
  WebAssembly e o Trunk.
- O HTML é semântico (`header`, `nav`, `main`, `section`, `article`, `footer`), sem `div` nem
  `span`, com um só `h1`, títulos em ordem e metadados para buscadores (descrição, Open Graph e
  dados estruturados schema.org em JSON-LD).
- O CSS se organiza em variáveis em `:root` e em camadas de cascata (`@layer reset, tokens,
  base, layout, componentes`), com um reset próprio em `reset.css`. Cores claras e escuras saem
  de `light-dark()` conforme a preferência do sistema, sem botão. Tipos e espaços são fluidos
  (`clamp()` com `vw`); o leiaute usa grid, flexbox e `svh`.
- O Rust passa a ser a linguagem das ferramentas. O crate deste repositório confere a página:
  semântica do HTML (`src/semantica.rs`) e variáveis do CSS (`src/variaveis.rs`), rodado por
  `cargo test`.
- O Biome, também escrito em Rust, formata e confere o HTML e o CSS.
- O typos sai: só conhece erros do inglês e recusava quase todo identificador em português
  («seletor», «componentes»), sem achar erro de verdade.

## Consequências

- O único `<script>` aceito é o de dados estruturados (`application/ld+json`).
- A regra `noRedundantRoles` do Biome fica desligada: `role="list"` nas listas sem marcador é
  proposital, porque o Safari tira delas a semântica de lista.
- O analisador de HTML usado na conferência (scraper) traz dependências em MPL-2.0, aceitas por
  exceção no `deny.toml`: são ferramenta de verificação e não vão com a página.
