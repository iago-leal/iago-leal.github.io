#!/usr/bin/env bash
# Verificação única do projeto: o gancho de pré-commit e a CI chamam este script,
# para que as duas pontas nunca divirjam.
#
#   scripts/verificar.sh          rápido: Biome, formatação, clippy e testes (pré-commit)
#   scripts/verificar.sh completo também licenças, alertas e origens das dependências (CI)
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_LOG=warn

etapa() { printf '\n==> %s\n' "$1"; }

etapa "biome (HTML e CSS)"
biome ci --colors=off

etapa "rustfmt"
cargo fmt --all --check

etapa "taplo (TOML)"
taplo fmt --check

etapa "clippy"
cargo clippy --all-targets --locked -- -D warnings

etapa "conferência da página (cargo test)"
cargo test --locked --quiet

if [[ "${1:-}" == "completo" ]]; then
  etapa "cargo-deny (licenças, alertas, origens)"
  cargo deny --locked check
fi

printf '\nTudo certo.\n'
