# 0001 — Fundação: Rust, Iced na web e mudanças por pull request

Data: 2026-12-02

## Contexto

Iago tem vários sistemas em produção e nenhum lugar onde mostrá-los. O portfólio será uma
página pública, que também servirá de bancada para experimentos de interface.

## Decisão

- A página é escrita em Rust puro, com Iced 0.14, compilada para WebAssembly pelo Trunk.
  O alvo padrão do Cargo é `wasm32-unknown-unknown` (`.cargo/config.toml`).
- O Iced desenha a página inteira num `<canvas>` (WebGL), com a fonte Fira Sans embutida,
  porque no WebAssembly não há fontes do sistema.
- As checagens são rustfmt, clippy com `-D warnings` (inclui o grupo `pedantic`), taplo para
  TOML, typos para ortografia e cargo-deny para licenças, alertas de segurança e origens.
  Ficam todas em `scripts/verificar.sh`, chamado pelo gancho de pré-commit e pela CI.
- O gancho é um script versionado em `.githooks/`, ativado com `git config core.hooksPath
  .githooks`, sem gerenciador de ganchos à parte.
- Toda mudança entra por pull request, com a CI do GitHub Actions obrigatória.

## Consequências

- Como o Iced desenha num `<canvas>`, o texto da página não fica no HTML: buscadores e leitores
  de tela não o enxergam. Se isso pesar, a saída é acrescentar ao `index.html` um resumo em
  texto, por decisão nova.
- O typos só conhece erros do inglês. Por isso não lê os Markdown, escritos em português, e as
  palavras portuguesas do código que ele confunde entram uma a uma em `_typos.toml`.
