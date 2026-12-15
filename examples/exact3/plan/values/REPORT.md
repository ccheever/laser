# Plan values handoff

Branch lane/plan-values includes origin/port/exact3 through ff3c572c6.
All four assigned production files reached native rung 3. There are no
blocked source lines in this group. Keep shipping Rust. Aggregate
integration still needs lead changes described in BLOCKERS.md.

| Highest evidence rung | Files | Rust lines in those files |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 4 | 1684 |
| 4 | 0 | 0 |

Page accounts for 223 lines, mismatch 85, shared 344 and value 1032.
No separate test files are assigned. Only the coordinator can set
rung 4. No reviewers were used under the lane brief.

## Audit steps

1. Compiler 378c10b8 and rustc 1.100.1 were measured at run time. The original gate passed. No values-specific silent findings appeared. Both f32 literals were bound to typed locals.
2. The portable driver passed under git archive on macOS arm64 with the lane variables unset. I compared file hashes and modification times in the plan subtree before and after. Linux x86-64 remains untested here.
3. With RUST_TREE unset a clean build produced both standalone and imported native modules, the owner, wire library and page Wasm.
4. The native diagnostic reached all 162 group functions. A separate successful projection marker appeared in the dependent Rust tests.
5. All four rows use wc -l. No test file is assigned. The evidence captures the compiler revision, binary digest, Rust version and commands.
6. Fixed a lost panic on invalid TypesId. The reference and adapter now agree for field lookup, typed, conforms and mismatch. Added 150 Rust cases for error order, checked index and length conversions, and exercised exact limits and rollback.
7. The 709 sampled mutations yielded 695 refusals and 14 equivalent changes, with zero timeouts. See oracle/kmutate.tsv and mutation-survivors.tsv. This is separate from the 49 targeted faults required by the full gate.

## Ownership and evidence

A K session owns allocation, slot generations, ordered children, holds,
refusal and release. Rust test callers get an immutable projection by
key and extent. The adapter retains the Rust enum, Rc option payload
and host mirror storage to satisfy borrowed Rust APIs. All original
shared and value method implementations are bypassed. No arcstr or
triomphe body supplies K behavior. The original Cargo manifest warns
that those dependencies are unused. The Rust test bridge relies on
std for its thread and channel. Joined K code has no such dependency.

* The group check passed 4912 pinned Rust vectors and 70 tests on
  each of native optimized, native ASan/UBSan and Pilot. All 49
  targeted mutations were rejected. Node matched 290 Wasm page cases.
* Native joined and imported builds each certified 1034 of 1404 sites.
  The wire build certified 478 of 643. The native and Wasm page builds
  each certified 158 of 213. The corresponding 370, 165 and 55 residual
  checks remain enabled. The standalone owner release build also passed.
* Offline locked release Cargo passed 164 unchanged exact-plan tests,
  three unchanged exact-plan-observe tests and three bridge tests.
  The dependent's string round trip recorded a successful K projection.
  Three existing ignores remain. Two need unstripped test executables
  and the third concerns a contiguous collection body allocation.
* The unmodified 81-source lead join failed to resolve row readers
  and counted generated function names inside byte literals as calls.
  Adding the readers in scratch exposed a separate digest return type
  mismatch in envelopes. An 82-file scratch diagnostic with the correct
  byte-count helper passed verification and a native release build.
  The lead coverage table also needs the corrected line counts.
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

Historical timing blocks adoption. The paired baselines predate Update 2. In 15 pairs each, K / shipping Rust medians were
1.63 for page, 2.60 for the value round trip and 2.38 for mismatch.
Direct shared string operations measured 5.65 and 5.47 times Rust
in two runs. The test adapter required median times of about 224 ms
and 12.6 ms per 256 operations, respectively.
Its per-operation thread messages and copies make it unsuitable for
production. See research.md and oracle/*.csv for paired timings, control
scatter, memory estimates and exclusions. Peak memory and an equivalent
Rust arena comparison remain unmeasured. Profile a direct joined consumer
in a separate pass before considering any switch.

Set RUST_TREE to the pin. Run ./check.sh here, then ./check.sh bench and
./check.sh ownerbench. See README.md, coverage.csv and evidence.json
for interfaces, scaffolding and receipt details.


During numeric test staging, environment setup changed the temporary
output variable. Four generated files were created outside the lane
in the shared tools directory. I verified their creation times, link
counts and contents against a scratch regeneration, removed only those
four new files and confirmed their absence. See research.md.
