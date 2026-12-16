# Response to the audits of the termination group

This answers `AUDIT.md` (the later audit) and `AUDIT-2.md` (the earlier
one), both of which refuted the port at `aa1a78cb3`. For each finding it
gives what changed and the check that now covers it. Unless a line says
otherwise, every claim was [observed] in the run recorded in
`evidence.json`: compiler `3214567e` (Update 7), rustc 1.100.1, Exact3
`fa6a2bcc`, macOS arm64. Run with
`RUST_TREE=<Exact3 checkout> ./check.sh`.

## Findings on wrong answers

### AUDIT F1 / AUDIT-2 F1: `NativeProps(a)` with `a >= 2^31` trapped

- Vector first: `e975f4ce3` added `native_{0,1,2147483647,2147483648,3878927220,4294967295}` and `pairs_{1,2}` to `oracle/cases.rs`. Before the fix, the native replay stopped on `native_2147483648`, `native_3878927220` and `native_4294967295` with `OverflowTrap`, and the parity suite failed `test_cl_term_native_2147483648` on all three arms. [observed, lane scratch `prefix-out.log` and `parity5.log`]
- Fix (`518e2e97d`): `cl_term_take_count` (`code.lsrk:92-98`) returns `CL_TERM_NONE` for a NativeProps count above 2^31-1, since that many pairs cannot fit a `u32` stack. The block then reads it as an uninterpretable body, and the site's bound is `FromInput(AnalysisIncomplete)`, as in Rust.
- Now covered by: the six vectors on the native and wasm replays and the three-arm parity suite; the generator's NativeProps operands (2^31, `u32::MAX`, random `u32`) on 1,000,000 plans; and kmutate (X1, `2*a` to `a`, is refused by `pairs_1`).

### AUDIT F2 / AUDIT-2 F2: Map/Filter on an empty stack counted no iteration site

- Vector first: `e975f4ce3` added `map`, `filter`, `map_add`, `filter_add`, `empty_64` and `empty_65`, Before the fix, the native replay found 0 iteration sites against Rust's 1 (2 against 1 for `empty_64`/`empty_65`), and six parity tests failed on all three arms. [observed, same logs]
- Fix (`518e2e97d`): `cl_term_block` (`code.lsrk:237-239`) records the callback site before the arity check, matching Rust's `note_iteration` before `pop()?`.
- Now covered by: those vectors in both replays and the parity suite, and the 1,000,000 generated plans. The generator draws Map and Filter at every stack depth, including empty, and an empty callback body one time in four.

## Mutations the check accepted

### AUDIT F3 (X1-X7) and AUDIT-2 F4 (M2, M3, M5, M6, M7)

Each mutation was reapplied to today's source with the lane's scratch tool `mutwasm.py`, which applies one text change, builds the K for wasm32 and replays the committed plans and the 20,000-plan sample. M5 and M7 then also run `private.lsrk`. Every one is refused [observed, lane scratch `xm.log`]:

| Fault | Site now | Refused by |
| --- | --- | --- |
| X1 `2*a` to `a` | `code.lsrk:98` | `pairs_1` |
| X2 `b<128` to `b<=128` | `values.lsrk:70` | `split_utf16` |
| X3 `x<y` to `y<x` | `calls.lsrk:53` | `min` |
| X4 dropped callback end refusal | `code.lsrk:275` | `past_64` |
| X5 frame walk `0..<a+1` | `code.lsrk:81` | `scope1` |
| X6 dropped saturation | `graph.lsrk:92` | corpus vector `src_semantics_corpus_resources_each` |
| X7 `2^52` to `2^51` | gone | `cl_term_trunc` now calls `base_trunc` from vendored libm (F5). Rounding at 4503599627370495.5 is a vector (`cases.rs:157`) and a generator constant |
| M2 `>256` to `>=256` | `code.lsrk:249` | `snapshot_256_false` |
| M3 `x-y` to `y-x` | `calls.lsrk:15` | `subtract` |
| M5 join budget 64 to 63 | `values.lsrk:132` | private `test_cl_term_join_budget` |
| M6 scalar width 32 to 31 | `calls.lsrk:100` | `join_scalar` |
| M7 `2^53` to `2^53-1` | `graph.lsrk:133` | private `test_cl_term_exact_integers` |
| K1 `result==0` to `true` | `values.lsrk:204` | `join_empty_range_true` |

The audits sampled, so the check now sweeps every implementation file.
`oracle/mutate.py` runs `kmutate FILE --max 40 --jobs 3 --seed 1254
--timeout 900` on all 13 K files. Stage 1 (`oracle/fault.py`) builds the
copy for wasm32 and replays `plans.gz`, `generated.gz` and `limits.txt`
through every exported entry point, then runs `private.lsrk`. Stage 2
rebuilds each stage-1 survivor natively and runs `cargo test -p
contract-lower` through the adapter. A fault both stages accept must be
listed in `mutation-survivors.tsv` with the reason the program is the
same, or the check fails. In this run kmutate seeded 486 faults. Stage 1 refused 452, stage 2 refused 2 (code.lsrk 229 and 334, which act only under cfg(test) seeds), 3 timed out (two in tables.lsrk, one in graph.lsrk), 29 matched the tsv, and none was unexplained. An earlier run on the same compiler found one unexplained fault, inputs.lsrk:58. The new `tabs_style_ids` contract refuses it, and the check was run again from the start (research.md).

To refuse the survivors of the earlier sweeps, the following were added:

- **Corpus vectors.** Every contract in the tree that lowers on its own (`app_*` and `src_*`, with source maps) is replayed. This found a real oracle defect: `oracle_spans` dropped the timer and sequence span tables, which the bridge passes (`be1bc3305`).
- **Contracts for empty plan tables** (`oracle/contracts.rs`): looks, sequences, paged resources (previous and next cursors), tab panels (carried, nested, single use, without back, root or id), guarded loop limits, a match over a literal optional, owned slots with writer shapes, a root derive's shape, a four-arm match whose When regions share a span, and rows past the counting range.
- **Plan cases** (`oracle/cases.rs`): Slice past a non-finite start, Min/Max of NaN, the nonnegative arithmetic rule, an empty callback item reaching a join, and warnings naming the locale, format and late slots.
- **Generator** (`oracle/generated.rs`): chained calls, calls joined at a branch, typed parameters, a second action and empty callbacks. Three plans past the committed sample are pinned as `pick*`.
- **Private K tests** (`oracle/private.lsrk`, 33): joins, list maxima, coverage labels, zero products, the navigation walk, scope keys, external slots, and the checked half of the span table.
- **The compile path.** The recorder now lowers each mapped contract with diagnostics and keeps the compiler's own termination warnings. Those are mapped through the bridge's 18-directory table (source map plus checked root), with and without a source map. Both replays call `append_warnings` with that table. Before this, nothing replayed the checked-root lookup (`warnings.lsrk:97-106`, `:152-159`), and six of its faults survived both stages (`scratch/probe2.log`).
- **The wasm replay** starts every pass at 192 cells and doubles on status 2, as the adapter does. It restores the published analysis before retrying warnings, calls `plan_warnings`, `plan_warnings_mapped`, `append_warnings` and `warning_id` directly, and clears the published list before an append. Every committed plan is therefore also refused and recovered at several sizes.

`mutation-survivors.tsv` explains 29 faults. They fall into four kinds:

- refusal continuations after a sticky `m[21]`;
- changes to `m[22]`, the work counter only `cfg(test)` reads;
- faults excluded by `Plan` validation (`validate_site_depth`, `MutationSlotOwned`, two arms per When region);
- one case where equivalence holds only for plans the compiler produces (the `tag==3` dedupe at `warnings.lsrk:123`), which the line says.

## Rust doing K's work

### AUDIT F4: two adapter methods could skip K

`oracle/adapter_checks.py` seeds five skips into the integrated adapter:

- Q1a: `iteration_sites` returns 0;
- Q1b: `has_warnings` returns `!bounds.is_empty()`;
- Q1c and Q1d: the admission predicate returns Rust's answer;
- Q1e: `coverage` returns the default.

Each run must either fail a test or leave the K entry point unreached in the call trace. The unmodified run must reach all 16 K entry points (R9). `oracle/adapter_surface.rs` compares every public query with Rust's recorded answers on the plan cases. In this run Q1a and Q1b each fail `public_queries_match_rust`, Q1c fails `render_switch_and_admission`, and Q1e fails `public_queries_match_rust` and `callback_nesting_remedy_names_the_followup_analysis`. Q1d returns exactly Rust's answer, so no test can fail; the trace shows its entry unreached, while the unmodified run reaches all 16.

### AUDIT F5 / AUDIT-2 F3: private math instead of `base/libm`

`f376d388b` vendored `base/libm/integral.lsrk` and `remainder.lsrk`. `cl_term_rem` calls `base_fmod`, and `cl_term_trunc`/`cl_term_round` call `base_trunc`, `base_floor` and `base_ceil`. Today `check.sh` reports both files equal to snapshots 005, 006 and 007, the newest (R13). The `oracle/math` crate compares K's fmod, trunc, floor and ceil bit for bit with Rust linked to `libm` 0.2.16 on at least 1,000,000 inputs each. It also records differences against the platform library (R8). In this run each function had 1,009,216 inputs, all bit-equal to `libm`, with 0 differences against the platform.

## Gaps in the evidence

### AUDIT-2 F5: duplicate coverage rows

The lead's `contract/lower/coverage.csv` no longer lists any `termination` path (`grep termination` finds none after merging `origin/port/exact3`). This group's `coverage.csv` is the only row for each of the nine files (R6).

### AUDIT-2 F6: no 1M generator

`check.sh` runs `plans --generated`. It builds 1,000,000 admitted plans from seed `0x9e3779b97f4a7c15` and compares Rust with K through seven entry points per plan: `check_new`, `check_warnings`, `check_with_render_bindings`, `bounds`, `plan_warnings`, `plan_warnings_mapped` and `append_warnings`. It also checks a million byte strings against `plan_utf8`. It prints the first differing input and fails. This run compared 1,000,000 plans and 1,000,000 byte strings (935,006 invalid UTF-8) with no difference.

### AUDIT F6: no native `laser test` (environment)

On this machine `laser test` links. The parity suite ran 237 tests (142 plans, 62 admission limits and the 33 private tests) on native -O3, ASan/UBSan and Pilot, and all 237 passed.

### Inputs the auditor tried

The auditor's 80 targeted cases became vectors where they named a class the check lacked: `split_utf16` (X2), the 4503599627370495.5 rounding rows (X7), `snapshot_256_*` (M2), and the NativeProps and empty-callback rows (F1, F2). Its generator seed is the check's. Its `eq_at` probe concern (`inputs.lsrk:3`, a needle that is not a literal) is covered by `test_cl_term_external_slots`, which matches and misses all three snapshot names on all three arms.

## Running from any checkout

`check.sh` names no lane and no absolute path. It takes `LASER`, `LASER_LEAN_CHECK`, `RUST_TREE` (or `EXACT3_BASE`), `CARGO_TARGET_DIR` and `LASER_CACHE_DIR` from the environment. `./check.sh library` builds, verifies and replays the K with no Rust tree. The K needs no generated source: every table it reads is in the committed `.lsrk` files.

## Coverage after this response

All nine rows are at rung 3: six sources `complete` (3,045 lines) and three test files `replayed` (644 lines). Each row's notes name what covers it. The rows that named findings (termination.rs, code.rs and values.rs, previously `partial` at rungs 2, 1 and 2) were raised only after this run passed every stage.
