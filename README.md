# portfolio-iago

Portfólio de Iago Leal, em Rust com [Iced](https://iced.rs), compilado para WebAssembly.

## Rodar localmente

```sh
rustup show                       # instala a toolchain do rust-toolchain.toml
brew install trunk typos-cli taplo cargo-deny
git config core.hooksPath .githooks
trunk serve --address 127.0.0.1   # http://127.0.0.1:8080
```

## Verificar

```sh
scripts/verificar.sh              # o mesmo que o pré-commit roda
scripts/verificar.sh completo     # o mesmo que a CI roda
```

Toda mudança entra por pull request; as regras do projeto estão em `AGENTS.md`.
