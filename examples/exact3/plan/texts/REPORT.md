# Plan texts audit handoff

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 3 | 1,291 | strings.rs, i18n.rs and surface_arguments.rs complete in K |
| 0, 1, 2, 4 | 0 | 0 | No other rows claimed |

## Seven checks

1. **Compiler** — The old gate passed on 378c10b8 with Rust 1.100.1. No plan/texts entry appeared in SILENT-FINDINGS.md and the implementation uses no f32 literals.
2. **Portability** — Ran the full gate, K-only replay and benchmarks on macOS Arm64 from a Git archive of f7c218a71, with lane variables unset. All 726 plan file hashes stayed unchanged. No Linux machine was available.
3. **Independent K build** — With RUST_TREE unset, the standalone and imported native builds passed. The latter imports 24 shared declarations. The three K builds replayed 1,487 vectors in 85 tests. Wasm matched 20 hour-cycle inputs.
4. **Runtime integration** — Both native libraries matched all 1,487 cases. Compiled K Wasm runs the scalar decisions for const and dynamic callers. The interpreter, Node and native libraries agreed on 14,926 inputs. The unmodified suites passed 164 exact-plan tests with three ignored and all 25 exact-core-eval tests. All seven additional client tests passed.
5. **Coverage** — wc -l gives 324, 673 and 294 lines respectively. All 93 K implementation functions were exercised. There are no separate test files assigned. The evidence records rustc --version, the compiler release pin and executable digest.
6. **Refusals** — All 23,903 injected append failures left the destination unchanged. Cases include oversized counts, malformed UTF-8, simultaneous errors, exact fits, retries and both array-size panics.
7. **Mutations** — All 45 hand-seeded faults failed tests. The second kmutate pass rejected 396 of 400 sampled faults across all ten implementation files. The four survivors are equivalent changes. See mutation-results.tsv and mutation-survivors.tsv.

The repository check passed all 22 cap regressions. The native Lean build approved 758 of 1,165 sites, leaving 407 residual checks. Wasm approved 11/25 scanner sites and 5/15 request sites. The lead should join base 002 text before reader and requests before plural and surface. See research.md for timing, memory and archive details.

## Limits and adoption

No assigned file remains blocked. Arena jobs still require native K.
Direct Rust const FFI is unavailable. The adapter executes the pinned
compiler's scalar Wasm subset and fails on unfamiliar instructions.
The lane excluded reviewers, so no panel or rung 4 is claimed.

Keep shipping Rust. In 15 alternating pairs per probe the median hour
lookup took 14.1% less time in K. Pseudo-localization took 84.1% more.
Building a dice record took 18.6 times the Rust time through native
FFI and 50.5 times through the const adapter on runtime inputs. There
is no integrated parity claim or change to the reference tree.
