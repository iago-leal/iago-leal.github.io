# portfolio-iago

Portfólio de Iago Leal, no ar em https://iago-leal.github.io/. A página é HTML e CSS puros, em `site/`; o Rust confere a página.

## Ver localmente

```sh
open site/index.html
```

## Verificar

```sh
rustup show                       # instala a toolchain do rust-toolchain.toml
brew install biome taplo cargo-deny
git config core.hooksPath .githooks

scripts/verificar.sh              # o mesmo que o pré-commit roda
scripts/verificar.sh completo     # o mesmo que a CI roda
```

Toda mudança entra por pull request; as regras do projeto estão em `AGENTS.md`.
