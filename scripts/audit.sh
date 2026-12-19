#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ -f "$HOME/.cargo/env" ]]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

echo "[1/6] cargo fmt --check"
cargo fmt --all -- --check

echo "[2/6] cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/6] cargo test"
cargo test --workspace --no-fail-fast

echo "[4/6] benchmark target compile check"
cargo bench -p vector27-bench --no-run

echo "[5/6] workspace verification manifest"
cargo run --quiet -p vector27-verify --bin vector27-verify > /dev/null

echo "[6/6] unsafe-code scan"
if grep -R --include='*.rs' -nE '(^|[^a-zA-Z_])unsafe[[:space:]]*(\{|fn|impl|trait)' crates fuzz; then
  echo "found unsafe code" >&2
  exit 1
fi
echo "no unsafe blocks, functions, impls, or traits found"

echo "audit passed"
