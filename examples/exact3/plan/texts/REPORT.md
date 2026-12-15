# plan-texts handoff

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 3 | 3 | 1,294 | strings.rs, i18n.rs and surface_arguments.rs complete in K |
| 0, 1, 2, 4 | 0 | 0 | No other rows claimed |

The three assigned files are complete in this experiment. The lead
owns whole-crate integration. See examples/exact3/plan/texts for the
coverage rows, evidence, oracle capture, adapter and paired samples.

## Evidence

- The source audit covered unresolved and duplicate names, literal
  needles, f32 use, signed slices, exported arenas and array sizes.
  Diagnostic rollback now has explicit limits at 8, 1,024 and 1,500.
- Lean approved 760 of 1,165 native sites with 405 residual checks.
  The imported build uses 24 of 48 eligible shared records. The two
  Wasm builds had 13/25 and 5/15 approved sites.
- 851 Rust vectors matched in 55 K tests on optimized native, sanitizer
  and Pilot. Both native libraries matched all 851 through FFI.
  Eight Wasm scanner vectors passed. Node, the const interpreter and
  both native libraries agreed on 14,926 scalar inputs. All 45 seeded
  mutations failed tests.
- Unmodified exact-plan passed 164 with three upstream ignores. All
  25 exact-core-eval tests and five additional client tests passed.
  npm run check passed including all 22 cap regressions.

## Integration and remaining limits

No file is blocked. Use base 002 text before reader and include
texts/requests.lsrk before plural and surface. The Rust adapter
executes the compiler's scalar Wasm for generic record constructors
and category name selection at compile time and runtime. K decides
which bytes to copy and when to refuse. The adapter projects the
borrowed slot returned by K. It preserves no Rust constructor body
and caches no constructed records. The Wasm interpreter accepts only
the instructions needed by the pinned build. Arena jobs still need
native K. See BLOCKERS.md for the compiler probes and workarounds.

Keep shipping Rust. In 15 alternating pairs per workload the median
hour lookup took 22.3% less time in K. Pseudo-localization took 84.9%
more time. Constructing a dice record took 18.2 times the Rust time
through the native ABI and 50.4 times through the const adapter on
runtime inputs. Whole-plan performance and adoption remain open.
No compiler or reference files changed. The lane brief excluded
reviewers, so no panel or rung 4 is claimed.
