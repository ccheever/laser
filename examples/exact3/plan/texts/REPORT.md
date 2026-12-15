# Plan texts audit handoff

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 3 | 1,291 | strings.rs, i18n.rs and surface_arguments.rs complete in K |
| 0, 1, 2, 4 | 0 | 0 | No other rows claimed |

## Independent audit

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for F-T1, F-T2 and F-E1.
The pinned binary search now agrees on the unfinished locale table.
A K cursor advances across callbacks. The integration client performed
44 fills of 20,000 names in 0.209 seconds wall time and verified all
880,000 callbacks. This checks the regression on this host only.

## Checks

1. **Inputs** — The clean Git archive at e31c23c2c used the current
   shared sources, compiler 378c10b8 and Rust 1.100.1 on macOS Arm64.
   [Evidence](evidence.json) includes the source and compiler digests.
   The six shared files and ten implementation files retained their
   hashes through the run. No Linux run was available here.
2. **K only** — With the Rust tree and lane variables unset, standalone
   and imported native builds passed. The latter uses 24 shared
   declarations. All 94 tests passed on optimized native, ASan/UBSan
   and Pilot. Wasm matched 20 hour-cycle inputs.
3. **Differential** — Each native library matched 1,643 Rust vectors
   and all 1,112,064 scalar whitespace decisions. Node, the const
   interpreter and native K agreed on 14,926 scalar cases.
4. **Integration** — 164 exact-plan tests passed with three ignored,
   all 25 exact-core-eval tests passed and all nine client tests passed.
5. **Coverage** — wc -l gives 324, 673 and 294 lines respectively.
   All 94 K implementation functions ran. The lead owns removal of
   three duplicate aggregate rows. See [BLOCKERS.md](BLOCKERS.md).
6. **Refusals** — All 25,274 single append refusals preserved the
   destination. Callback discovery visited exactly 20,000 pieces for
   20,000 adjacent names with no arena appends.
7. **Mutations** — All 52 hand-seeded faults failed tests. The refreshed
   kmutate pass rejected 396 of 400 changes across the ten files.
   [Four equivalent changes](mutation-survivors.tsv) remained.

The [archive rerun](mutation-evidence.json) matched all 400 mutation
rows with no timeouts. The repository check passed all 22 cap tests.
Native Lean approved 778 of 1,186 sites, leaving 408 residual checks.
Wasm approved 11/25 scanner sites and 5/15 request sites. See
[research.md](research.md) for the costs and remaining limitations.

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
