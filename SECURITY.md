# Security Policy

## Research-only status

**AETHERYX — VECTOR-27 is research software. It is not a security product.**

- Do not use any code, parameter set, artifact, or document in this repository to protect real
  secrets, identities, communications, or infrastructure.
- The `vector27-kem-exp` and `vector27-sign-exp` crates intentionally do not implement a KEM or a
  signature scheme. They expose only status metadata and refusal errors.
- No candidate in this workspace has a hardness proof, a reduction, a concrete security estimate,
  a benchmark-backed performance advantage, or an approved parameter family.
- The laboratory primitives are not designed or reviewed for constant-time execution and must not
  process production secrets.
- The deterministic `LabRng` is for reproducible experiments only; it must never generate
  production keys.
- No production secrets, API keys, private keys, or credentials are stored in this repository.

## What counts as a security issue here

Appropriate reports include:

- an error in a mathematical primitive or attack implementation that could mislead the research
  record;
- a reproducible counterexample that changes the stated status of a candidate;
- an unintended production-use path or a path that bypasses the construction gate;
- a serialization or validation defect in the experiment/artifact tooling;
- a documentation claim that overstates security, novelty, or evidence.

Because this is research software with no deployment, there is no security support commitment and
no warranty. See [SECURITY_MODEL.md](docs/SECURITY_MODEL.md) and
[THREAT_MODEL.md](docs/THREAT_MODEL.md) for the research security model.

## Reporting

Open a local issue or report to the repository maintainer with:

1. the affected file, crate, or artifact;
2. the exact command, seed, and parameters needed to reproduce;
3. the observed behaviour and the expected behaviour;
4. whether the finding is a mathematical error, implementation defect, tooling defect, or
   documentation overclaim.

Do not publish exploit material against real systems. This repository does not authorize testing
against systems you do not own or have permission to test.

## Gate rule

A future experimental KEM or signature construction must not be added until:

1. a hardness candidate survives documented attack and leakage analysis;
2. the hardness assumption and security game are stated precisely;
3. a proof or reduction and all limitations are recorded with the required claim status;
4. constant-time, encoding, protocol, and interoperability obligations are addressed; and
5. the user explicitly approves moving beyond the research gate.

Until then, the refusal paths in `vector27-kem-exp` and `vector27-sign-exp` are the intended
behaviour.
