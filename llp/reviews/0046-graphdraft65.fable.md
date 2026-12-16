# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/graphdraft65.txt, SHA-256 054a6ca8713c4902b47044343a35c9cc014cab52f453ee97e2e6aae9b005b21c

**Direction.** Right destination, wrong unit. .044 bundles an assembler, a machine-state type system, a loan memory model, a relational prover and a benchmark protocol, and never sizes step one. Three gaps matter for a long-lived design:

- **No abstraction.** Without total, non-executing templates over registers, widths and labels, authors copy-paste and pressure returns to compiler vocabulary. Decide now.
- **Annotation load.** Declaring state at every label makes a proof script. Require it only at entry, exits and cycle cutpoints; infer the rest and print it in the query.
- **Trusted table.** Compiler and checker share it, so "independent" only means self-consistent. Anchor each row to the Arm specification and to randomized single-instruction differential runs on hardware.

**First executable step.** No proofs yet:
1. Table rows for exactly .043's ~14 instruction forms, assembling to words identical to .043.
2. The query.
3. A concrete interpreter diffed against the K body on Pilot, including `lo&3≠0` partial-overlap rows.

Then add machine safety and equivalence as separately named tiers. Exit relations must derive from the signature, never the author, or a vacuous relation passes.

**Query vs execution.**
- **Query:** rejects only what prevents offsets (syntax, unknown or unencodable instruction, unresolved or duplicate label, displacement range). Unreachable blocks, falloff, W/X mixups, stale flags and open obligations are findings. It emits no words, certificates or reusable cache.
- **Execution:** rejects every finding, proof timeout, and hash or linked-word mismatch. Make the final list a mutation corpus where each mutant dies by its named rule.

**Gate.** The forward scan and byte scanner are named in the RFC, so they are not holdouts. Someone outside the tool authors should pick the holdout after the freeze. Pass means zero compiler or checker changes and single-instruction table rows only.

**Rust.**
- **In-loop:** .043's `cmp w9,w7; b.hs` is already the bounds check, so safe Rust can plausibly emit this loop.
- **Controls:** the hand-code control ties by construction, "identical placement" is inexpressible in safe Rust, and shipping Rust is a product baseline.
- **Where K can win:** at region scale: state kept in v0–v3 across passes, guards proven once, schedule drift as a build error, and proven equivalence to the spec.
- **Fairness:** match fuel and panic behaviour, pin toolchains, publish the safe control's assembly, and record ties as ties.
