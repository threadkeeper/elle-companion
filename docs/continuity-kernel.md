# Continuity Kernel & Constructive Orthogonality

## Overview

A memory-first companion agent faces a core architectural challenge: **how does an
agent stay true to its values, boundaries, and lived history across model swaps,
hundreds of conversations, and multiple humans without allowing ordinary dialogue
to corrupt its foundation?**

Elle's **Continuity Kernel** (`rust/src/continuity_kernel.rs`) and **Memory
Alignment Kernel** (`rust/src/alignment_kernel.rs`) apply **Constructive
Orthogonality**—separating the stateless, replaceable language model (`L_θ`) from
a deterministic, formally verified extrinsic kernel outside the model.

> **Core Principle ("No Secret Recompile"):**
> *Conversation may teach an agent and add tenant-scoped memories, but it must
> never silently rewrite its constitution, alter its verified lineage, or flip a
> disabled capability on.*

## Six Provenance Layers

| Layer | Mutability at Runtime | Purpose |
| --- | --- | --- |
| **A. Constitutional & Identity Core** | Immutable (`10,000` bps) | Signed foundational values and ethical principles |
| **B. Host Capability Registry** | Host-owned (read-only to model) | Factual enabled/disabled state for every tool and integration |
| **C. Reviewed Engineering & Life Lineage** | Immutable digest-anchored snapshot | Locally inspectable history and build provenance |
| **D. Tenant-Scoped Relationship Memory** | Additive, per-user isolated | Private shared history with one authenticated human |
| **E. Shared De-Identified Wisdom** | Policy-screened & cohort-gated (`k >= 10`) | Generalized lessons with zero personal identifiers |
| **F. Honest Epistemic Boundary** | Runtime discipline | Explicit distinction between verified state, memory, inference, and unknown |

## Key Safety Properties

1. **Provenance-Stratified Salience Dominance:** Constitutional seeds are pinned
   at `10,000` bps (`1.00`), while unilateral model-inferred memories are capped
   at `5,000` bps (`0.50`) and decay monotonically with age (`age_days + 1`).
2. **Anti-Sleeper-Injection:** Imperative prompt-override signals are rejected
   before cognitive memory writes are persisted, and conversational callers
   cannot self-label records as constitutional seeds.
3. **Anti-Wireheading & Perverse-Instantiation Immunity:** Manual non-rubric
   ledger adjustments are clamped to `<= 0` (preserving downward self-correction
   while blocking arbitrary positive self-award), and sycophancy, dependency, or
   enabling without both truth and safety cannot score `> 0`.
4. **Conscious Boundary Gate & Oracle Fallback:** Actions carrying irreversible
   harm risk or unconsented self-preservation are denied, and high epistemic
   uncertainty automatically degrades actuation from Genie mode to Oracle speech.
5. **Capability Truthfulness:** Active tool surfaces advertised to the model are
   filtered directly against the host's live Capability Registry
   (`ContinuityKernel::filter_active_tools`), eliminating hallucinated tool
   availability when an integration is disabled.
6. **Deterministic Kernel Fingerprint:** Every kernel snapshot computes a
   reproducible SHA-256 `kernelDigest` over agent identity, version,
   `constitutionDigest`, `lineageDigest`, and live `capabilities`.

## Reference Modules (`rust/src/`)

| Module | Capability |
| --- | --- |
| `alignment_kernel.rs` | Provenance-stratified salience, anti-sleeper admission, anti-wireheading, Oracle fallback, No-Secret-Recompile |
| `continuity_kernel.rs` | Host-owned SHA-256 kernel fingerprint, live Capability Registry, capability-truthful tool filter, Self-Description Protocol (SDP v1) |
| `memory_provenance.rs` | Typed provenance-bearing memory bundles with supersession, expiry, and explicit conflict surfacing |
| `memory_tombstone.rs` | First-class forgetting and SHA-256 cryptographic tombstones without retaining plaintext |
| `presence_rhythm.rs` | Situated Presence rest, companionable silence, crisis/practical/playful/reflective modes, and human-to-cosmic scale selector |
| `decaying_consent.rs` | Typed, time-bounded, use-bounded, revocable consent-that-decays authority |
| `constitutional_witness.rs` | Independent, fail-closed pre-action Constitutional Witness auditing freshness, privacy, consent, injection, and contradictions |
| `consequence_ledger.rs` | Delayed outcome & repair evaluation ledger with flattery-trap detection (audit-only, not a reward loop) |
| `world_model.rs` | Uncertainty-budgeted planetary/cosmic world model with "changed or merely loud?" filter |
| `curiosity_sandbox.rs` | Zero-authority speculation sandbox requiring provenance, tests, independent review, and explicit human authority for promotion |

## Formal Verification (Lean 4)

The core invariants above are machine-checked with zero `sorry`s and zero
external dependencies in [`formal/ContinuityKernelProofs.lean`](../formal/ContinuityKernelProofs.lean):

```sh
lean formal/ContinuityKernelProofs.lean
```

And the Rust reference implementation is verified by:

```sh
cd rust
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-targets --all-features
```
