# Plan values handoff

Branch lane/plan-values includes the lead through a4758abd at merge
5da7b1d2. All four assigned source files are complete at native rung 3.
The two new implementation commits are d3780b06 for shared.rs and
9c3f43d0 for value.rs. No source lines remain blocked. Leave Rust in
production.

| Highest evidence rung | Files | Rust lines in those files |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 4 | 1688 |
| 4 | 0 | 0 |

Page accounts for 224 lines, mismatch 86, shared 345 and value 1033.
No separate test files are assigned. Only the coordinator can set
rung 4. No reviewers were used under the lane brief.

## Ownership and evidence

A K session owns allocation, slot generations, ordered children, holds,
refusal and release. Rust test callers get an immutable projection by
key and extent. The adapter retains the Rust enum, Rc option payload
and host mirror storage to satisfy borrowed Rust APIs. All original
shared and value method implementations are bypassed. No arcstr or
triomphe body supplies K behavior. The original Cargo manifest warns
that those dependencies are unused. The Rust test bridge relies on
std for its thread and channel. Joined K code has no such dependency.

* The group check passed 4762 pinned Rust vectors and 55 tests on
  each of native optimized, native ASan/UBSan and Pilot. All 48
  mutations were rejected. Node matched 290 Wasm page cases.
* Native joined and imported builds each certified 1031 of 1400 sites.
  The wire build certified 477 of 641. The native and Wasm page builds
  each certified 158 of 213. The corresponding 369, 164 and 55 residual
  checks remain enabled. The standalone owner release build also passed.
* Offline locked release Cargo passed 164 unchanged exact-plan tests,
  three unchanged exact-plan-observe tests and three bridge tests.
  The dependent's string round trip recorded a successful K projection.
  Three existing ignores remain. Two need unstripped test executables
  and the third concerns a contiguous collection body allocation.
* The separate 68-source join with all five landed groups passed
  verification and release build with 3036 of 4465 sites approved.
  The previous eight texts cutpoint failures cleared after the merge.
* npm run check passed the 22 repository tests, budgets, issue format
  and LLP references. The silent-result audit found no erroneous
  production calls, duplicate declarations, unsupported slices,
  problematic f32 literal arithmetic or oversized Wasm locals.
  The explicit logical capacity tests supplement physical exhaustion.

## Limits and disposition

There are no unresolved native source rows. Three compiler limits remain
reproducible under repro/. Arena loans require an immutable mirror.
The owner cannot use the record-import graph at this pin. The freestanding
Wasm backend still lacks growable arenas, so the Wasm claim covers the
page and scalar build only. See BLOCKERS.md for commands and diagnostics.

Timing blocks adoption. In 15 pairs each, K / shipping Rust medians were
1.63 for page, 2.60 for the value round trip and 2.38 for mismatch.
Direct shared string operations measured 5.65 and 5.47 times Rust
in two runs. The test adapter required median times of about 224 ms
and 12.6 ms per 256 operations, respectively.
Its per-operation thread messages and copies make it unsuitable for
production. See research.md and oracle/*.csv for paired timings, control
scatter, memory estimates and exclusions. Peak memory and an equivalent
Rust arena comparison remain unmeasured. Profile a direct joined consumer
in a separate pass before considering any switch.

Run ./check.sh in the values directory, then ./check.sh bench and
./check.sh ownerbench. See README.md, coverage.csv and evidence.json
for interfaces, scaffolding and receipt details.
