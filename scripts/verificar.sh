#!/usr/bin/env bash
# Verificação única do projeto: o gancho de pré-commit e a CI chamam este script,
# para que as duas pontas nunca divirjam.
#
#   scripts/verificar.sh          rápido: formatação, ortografia e clippy (pré-commit)
#   scripts/verificar.sh completo também dependências e a compilação da página (CI)
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_LOG=warn

etapa() { printf '\n==> %s\n' "$1"; }

etapa "rustfmt"
cargo fmt --all --check

etapa "taplo (TOML)"
taplo fmt --check

etapa "typos (ortografia)"
typos

etapa "clippy (wasm32)"
cargo clippy --all-targets --locked -- -D warnings

if [[ "${1:-}" == "completo" ]]; then
  etapa "cargo-deny (licenças, alertas, origens)"
  cargo deny --locked check

  etapa "trunk build --release"
  trunk build --release --locked
fi

printf '\nTudo certo.\n'
