# Contributing to AETHERYX

AETHERYX is a research-only algebraic cryptography laboratory. Contributions are judged first on
mathematical honesty and reproducibility, not on speed of implementation.

## Required research discipline

1. **Classify every claim** as `ESTABLISHED`, `PROPOSED`, `PROVEN`, `DISPROVEN`, or `UNKNOWN`.
2. **Attach evidence** (citation, proof artifact, experiment, counterexample, attack, analysis, or
   negative result) to every non-trivial claim.
3. **Never invent** citations, proofs, reductions, test results, benchmark numbers, security
   levels, or novelty claims.
4. **Preserve negative results.** A failed attack, singular system, non-convergent iteration, or
   disproven candidate is a valid documented outcome.
5. **Separate implementation from proof.** Passing tests do not establish cryptographic hardness.
6. **Do not add KEM or signature constructions** while the construction gate is open. The
   `vector27-kem-exp` and `vector27-sign-exp` crates must keep returning `NotInstantiated` and
   refusing construction until the user approves a gate transition.
7. **Do not use production secrets** in tests, examples, fixtures, or experiment records.

## Code standards

- Keep `unsafe` out of the workspace; crates use `#![forbid(unsafe_code)]` where applicable.
- Every public item needs documentation (`#![deny(missing_docs)]`).
- Use `Fp61` for `GF(2^61-1)` experiments unless a record explicitly justifies another field.
- New mathematical operations need unit tests, boundary/malformed-input tests, and, where useful,
  property or reference tests. Follow the evidence-class naming conventions in
  `docs/EXPERIMENT_PROTOCOL.md` §9: distinguish mathematical verification tests, Proptest
  property tests, defect regression tests (new ones use `regression_<short-defect>`), and smoke
  experiments (`SMOKE-<CANDIDATE>-<OPERATION>` JSONL records). Proptest regression seeds belong
  in the corresponding `.proptest-regressions` file and are not themselves tests.
- New candidates need a descriptor, a hardness-experiment record, a research record under
  `docs/research/`, an attack/leakage analysis, and an explicit unresolved-questions list.
- Experiments must record seeds, parameters, environment metadata, observations, outcome, and
  limitations. Do not discard inconclusive or error outcomes.
- Benchmark results must use the methodology in `docs/EXPERIMENT_PROTOCOL.md`; do not commit
  invented or unlabelled timing claims.

## Local checks

```bash
bash scripts/audit.sh
```

or individually:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --no-fail-fast
cargo bench -p vector27-bench --no-run
cargo run -p vector27-verify --bin vector27-verify
```

The smoke experiment is:

```bash
bash scripts/run_smoke.sh /tmp/aetheryx-smoke.jsonl
```

## Documentation standards

- State the exact relation, public data, witness, legitimate operation, leakage, related known
  problems, attack approaches, and unresolved questions.
- Distinguish the research target from what the code currently demonstrates.
- Cite primary standards and papers where possible, with version, DOI or stable identifier, and
  URL.
- Update `docs/DECISIONS.md` when a design decision changes the research direction or claim status.
- Keep the requirement register statuses in `crates/vector27-core/src/requirements.rs` and
  `docs/reports/REQUIREMENT_STATUS.md` consistent.

## General repository rules

- Do not push or modify remotes without explicit permission.
- Do not modify unrelated projects or untracked user work.
- Keep commits scoped to the research change they describe.
