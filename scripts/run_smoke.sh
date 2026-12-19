#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

if [[ -f "$HOME/.cargo/env" ]]; then
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

output="${1:-results/batch02-smoke.jsonl}"
mkdir -p "$(dirname "$output")"
cargo run -p vector27-attacks --example batch02_smoke -- "$output"
