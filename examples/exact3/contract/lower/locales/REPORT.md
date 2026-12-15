# Contract lower • locales

The six assigned source files account for 909 physical lines at rung 3.
No files or lines remain at rungs 0, 1 or 2. The independent review confirmed
all six rows at rung 3. Only the coordinator sets rung 4. The scope excludes all other lowering groups. The group contains
coverage.csv, evidence.json and the details of the checks in research.md.

## Audit checklist

1. **Toolchain** — The full check used Laser 9d7587d8 from K_PIN, Rust 1.100.1 and Exact3 fa6a2bcc. No affected silent finding or f32 arithmetic was present in the six implementations.
2. **Clean checkout** — The group check passed in a git archive of 0b10b07c1 on Linux x86-64 with LANE_ROOT and LANE unset. The hashes of all 55 archived group files were unchanged. macOS arm64 remains untested.
3. **Rust-free build** — With RUST_TREE unset, native and Wasm built and 147 tests passed on optimized native, ASan/UBSan and Pilot. Lean certified 750 of 1,243 production sites and left 493 runtime checks.
4. **Runtime calls** — The adapter matched 819 vectors and every one of 19 omitted calls was detected. All 387 integration tests passed, including 205 default lower tests, 177 dependent tests and the five ignored cases.
5. **Coverage** — Six source rows total 909 lines by wc -l. There are no assigned test files. Every path now occurs once across the port.
6. **Results and limits** — All 19 million generated entry comparisons, one million projection cases, 30,168 ICU probes, 1,110 CLDR records and 1,110 short-buffer refusals matched. The escape table matched 1,112,064 Unicode scalars. All 147 batches also passed on Wasm.
7. **Faults** — The check rejected 23 targeted edits. Across eight implementation files kmutate rejected 315 of 320 sampled edits with zero timeouts. The five survivors have equivalence explanations in mutation-survivors.tsv.

The unmodified lower and exact-engine-origin suites together called K
in all six modules. The ignored runs added three operand-limit tests
and two origin-model tests including 200 sessions and seed 1245. The
adapter borrows the surrounding job, compiler and Plan producers and
allocates temporary projections. Its role is detailed in README.md.

The eight paired CSS number samples each accepted 120,000 of 240,000
calls. Median elapsed time was 2.127 ms for K and 2.351 ms for Rust.
The portable child measurement reported 10,752 KiB peak RSS including
startup. The shared machine gave noisy timings. See oracle/bench-review.csv.

The repository check passed all four parts, including 22 regression
tests and the issue and LLP checks.

## Independent review

No outstanding blocker. Both previously accepted mutations fail on
the 16 additional extension-key vectors. Variable comparisons use
bounded byte loops. All 19 shared base files match snapshot 006.
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for reproduction results.

The existing u32 slice and format batch limits and the quadratic
duplicate-variant scan are described in README.md. The auditor
observed matching results through 4,000 distinct variants.

## Earlier findings and reruns

The generated locale input at index 50, de-Adlm-A-💬-Arab-h0-ABCDE-IL,
returned true from Rust and false from K. The ICU extension fix and
16 regression cases now pass. An unconditional end-cursor advance
survived mutation testing until a direct u32 limit test was added.
An odd output loan with a missing base failed in Wasm with
`AssertionError [ERR_ASSERTION]: laser_test_cl_locales_strings_edges`.
The pair bound now rejects it before writing. I stopped the superseded
archive run during format generation, producing `Broken pipe` and
`Rust -6, adapter -15`. The fresh archive completed all stages.

## Earlier development failures

The Rust fixture reported E0308 for Strings versus Arc<Strings>.
The first wrappers reported “unexpected > after inclusive range” and
E0599 on Attr.span. The first media fault anchor raised
“AssertionError: !=0x7ff0000000000000”. The first CLDR input manifest
failed “assert len(p.stdout.splitlines())==len(tags)”. The direction
loops and later an enlarged format test reported “Lean cutpoint check
failed. Function not proved.” Revisions and successful reruns are in
research.md and lane BLOCKERS.md. One early frame mutant needed a
manual stop. A media sweep wrapper reported “unexpected EOF while
looking for matching” after an edit during the run. All 40 media
results were already recorded. Replays of the three survivors failed
as expected with added tests. The final frame sweep reported “40
seeded, 40 refused, 0 timed out, 0 SURVIVED”. The stock Rust builds
warn that web_page, is_frame_command and SESSION_ACTIONS are unused
because their internal consumers now call the K definitions.
