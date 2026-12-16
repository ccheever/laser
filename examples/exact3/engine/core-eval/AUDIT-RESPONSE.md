# Core evaluator audit response

## Rounds 3 and 4 closed on compiler 3214567e

This section answers round 4 (`AUDIT.md`, laser 03cc742837), which
carries round 3's R1 to R6 and adds R7 to R10 on the published shared
API. The lane merged port/exact3 at 03cc742837, which holds compiler
update 7 (3214567e). Every hash and Lean total was made again on that
compiler: `oracle/proof-baseline.json` records evaluator 3,557/5,155 (1,598 residual) and
redirect 2,230/2,568 (338 residual) (approved/total CheckIr sites). The
lessons added to WORKAROUNDS at 03:30 (R9 to R12) and 17:20 (seven
findings across 31 reviews) were applied; each is listed after the
table.

| Finding | Change | Check that now covers it |
|---|---|---|
| R1 snapshot label | `vendor/base/SNAPSHOT` and `oracle/base.json` say 007; the 14 files were already equal to 007. `oracle/base.py` compares each file with every published snapshot, prints the snapshots it equals and the newest, and fails only when a file equals none (R13) | `base.log`: `base vendored 007 newest 007 stale 0`. STALE-BASE.tsv lists `text.lsrk 001`; the copy equals 005, 006 and 007 byte for byte |
| R2 bash 3.2 | `oracle/run.sh` has no heredoc inside `$(...)` or `<(...)`. `oracle/libs.py` reads cargo's JSON and prints the search flags, which are read with a `while read` loop | Not run under bash 3.2 here (no such shell on this machine). The scripts were checked for bash 4 constructs and the Python parses at 3.9 |
| R3 release wrap guarded only by Lean | Harvest and observe are release builds, as shipped. New Rust rows: `NonFiniteSourceArgument` and `Question(Argument)` at `usize::MAX` and `usize::MAX-1` (group traps) and group `marks` from `run_marked` with step PCs at `usize::MAX`, `usize::MAX-1` and 2^32 | A2 and A7 refused at `group 48 row 0`, A9 at `group 40 row 0` (`km.py core`) |
| R4 trap Debug/PartialEq derived | K prints `Debug` and `{:#?}` of `Trap`, `ReadSite` and `QuestionSite` (`ce_debug`, `ce_debug_site`, `ce_debug_pretty`) and compares them (`ce_same_trap`). `prepare.py` drops those derives from the copied types and asserts each occurs once | Group `debug`: 1,945 Rust rows replayed in K and through the facade; `audit_debug_forms` on both sides. `Clone`, `Copy` and `Eq` (a marker) stay derived; formatter flags other than `#` are not applied |
| R5 facade may answer in Rust | `oracle/adapter/each.py` skips K one binding at a time and then inside one facade entry at a time (R9 per adapter entry, below) | `each binding: 59 skipped one at a time, 59 refused, 0 survived, 196 unbound` and `each entry: 63 facade entries skipped one at a time, 62 refused, 1 equal to their skip on the whole domain (entries.tsv), 0 unexpected survivors` |
| R6 wire refusal only nonzero | `sweep.rs` classifies each Rust `lower` error (six codes) and compares K's code and value; every code must occur | `direct.log`: lower refusals by code `[0, 211699, 19064, 913, 29443, 19607, 123696]` (index 0 is unused; all six codes occur) |
| R7 job depth | Group `shared` (4,841 Rust rows). 4,000 are programs: targeted rows first (stores at depths 0, 1, 2, 63, 64 and 65 with slot details, long programs, refused calls, deep nesting, locals), then generated host-free programs at depths 0, 1, 63 and 64 up to 4,000 | S1 refused, `test_ce_shared_0` |
| R8 refused flag | The same group holds 6 refused traps (codes 13 and 15) | S2 refused, `test_ce_shared_6` |
| R9 `ce_eval_equal` mode | 841 value pairs against Rust `equal`, NaN classes and signed zeros included | S3 refused, `test_ce_shared_68` |
| R10 PC table and detail | Programs to PC 9,001 (lengths 28 to 1,000 with tails) and traps that carry a detail (codes 5, 7, 15, 17). Replayed through copies of `shared/eval_types.lsrk` and `shared/eval.lsrk` only (`oracle/shared_replay.lsrk`), in `check.sh` and in `km.py shared` | S4 and S5 refused, `test_ce_shared_0` |

The shared replay found two real differences in the published API, now
fixed in `ce_eval_trap`: `CeTrapInfo.op` held the instruction's opcode
for every trap, and `pc`/`detail` held raw words for variants without
those fields. A field the Rust variant lacks is now 0 (EXPORTS.md), and
the replay compares op, pc and detail for every code.

### The facade asked the scope for routes on every run

Running the new `shared` group through the facade found a difference
in scope interaction: the facade called `Scope::routes()` at the start
of every run and of every derive body, to project the table into the
plan. Rust calls it only inside a routing call. The facade's `observe`
skipped 1,850 programs that the Rust harvest recorded, because the
harvest drops any program whose run touches the scope. K now asks for
the table with request 169 at each routing call, only for a plan that
ends in one zero byte (the facade's); the host replies with the table
or Unit. Plans without that byte (the replay, the shared API) carry
their table as before. A redirect resolved before the request is kept
in state word 12 across it. All 4,841 shared rows then matched through
the facade. Rust asks one to four times within one call; K asks once.
`test_ce_drive_routes_request` and `test_ce_route_table_at_end` cover
the request.

### WORKAROUNDS lessons

- **R9 per adapter entry.** `skip.py` inserts an entry scope at the top
  of each public facade function and trait method (63 entries;
  the 115 handler trampolines generated from K's tables share one
  template and count as one). With `CE_SKIP=entry:ID` every K call in
  that entry's dynamic extent returns zero. An entry that calls K and
  returns the Rust answer is unchanged by that, so the check fails.
  Result: 62 of 63 refused, 1 listed with its argument. The first run left five bindings and three
  entries standing, each of which the check had never exercised:
  `audit_call_tables` (the roster's eight unsupported calls and handler
  identity by address), `audit_overflow_panics` (a marker at PC
  `usize::MAX` and argument `usize::MAX` panic exactly when the build
  checks overflow) and `audit_nested_derive_cut` (a derive evaluated at
  read time succeeds and leaves its frame, or refuses a slot whose
  owner's cut is below the frame's) now refuse each of them.
  `bridge::supported_opcode` is listed in `oracle/adapter/entries.tsv`:
  the reference has a handler for all 61 opcodes, so the answer is
  `true` everywhere, and a skipped `ce_instruction_width` gives 0,
  which is not `CE_BAD`, so it is `true` too.
- **R10 serde derive.** No serde derive or serde call does a row's work
  in the facade; `serde_json` is used only by the reference harvest.
- **R11 a million generated inputs.** The parsers already had million-
  input sweeps (angles, wire, parseNumber, dates, native_props, all
  Unicode scalars). The new shared API takes bytecode: 4,000 generated
  programs plus targeted rows, below a million; the wire sweep covers
  the same `lower` at 1,000,000 inputs.
- **R12 a limit below the binding's own.** Every facade buffer that
  grows by doubling now stops at `u32::MAX` (`grown` in `bridge.rs`,
  `redirect.rs`, `lists.rs`). A K slice length is a u32, so an argument
  of 4 GiB or more still cannot reach K in one slice; the facade does
  not split such arguments (coverage notes).
- **R12 build setting.** Rust's `n + 1`, `argument + 1`, `pc as u32 + 1`,
  `step.pc + 1` and `MAX - used` follow `overflow-checks`. The facade
  gated all four sites on `debug_assertions`. It now measures the
  setting (`overflow_checks` in `bridge.rs`) and passes it to K (state
  word 22). `oracle/adapter/settings.sh` runs the audit tests on both
  sides with overflow-checks on and debug-assertions off, and the
  reverse: in both settings, 31 audit tests with 0 failures on each side and equal wide-field traces (180 lines).
- **R4 sign of zero from f32 min/max.** The core-eval reference has no
  float min or max; not applicable.
- **Cached mutation results.** Each row of `mutation-results.tsv` names
  the compiler and an inputs digest (`oracle/inputs.py`: the K file,
  every K test and replay module, the vectors, the runner, every
  vendored file and the pin). Kept rows carry the digest of the commit
  that recorded them.
- **The check must be able to pass.** Every cargo suite runs to the end
  and its failures are compared by name with the stock crates' own
  suite (`oracle/suite.py`): the stock suite ran 35 tests with 0 failures; the facade suite (68 tests in 9 binaries) and the reference tests (44) have 0 failures, so none falls back on a stock failure.

### Mutation sweep on 3214567e

The edited K files were swept again: `traps.lsrk` and `lib.lsrk` with
seeds 1 and 2, `shared_api.lsrk`, `calls.lsrk`, `routes.lsrk` and
`types.lsrk` with seed 1 (types has no eligible edits). `lib.lsrk` and
`calls.lsrk` changed again for request 169 after their first run, so
their rows come from a second run on the final text. The 84 recorded
edits: 72 refused on the first run and 12 survived; 7 of the 12 are now
refused and 5 remain. The superseded first runs of `lib.lsrk` and
`calls.lsrk` left survivors of their own, and those got tests too.
Across all runs, every survivor but five now has a K test or replay
check that refuses it:
`test_ce_uri_unreserved`, `test_ce_concat_charge`,
`test_ce_tracked_call_failure`, `test_ce_cut_width`,
`test_ce_checked_wire`, `test_ce_resolved_reply`,
`test_ce_rebase_cursors`, `test_ce_debug_pretty_balance`,
`test_ce_call_result_depth`, `test_ce_route_table_at_end`,
`test_ce_return_in_callback`, the redirect resume in
`test_ce_drive_delegated_redirect`, the list-shaped router in
`test_ce_route_limits`, and the op comparison of the shared replay.
The five that remain (`traps.lsrk` 54, 138 and 147, `lib.lsrk` 231 and
233) skip a `return false` after a failed write; the writer's error is
sticky and the next write fails, so the function returns false with the
same error (`mutation-survivors.tsv`). The other 228 rows keep the
compiler (91ed8193) and digest they ran under: their files did not
change. The vectors gained groups and the K tests gained tests since;
neither can turn a refused edit into a survivor.

### Coverage

`coverage.csv` rows are unchanged in status; four notes were added.
The `lib.rs` row names what stays Rust: the `Clone`, `Copy` and `Eq`
derives of the trap and site types, the `Debug` derive of `Demand`,
and formatter flags other than `#`. It also records the overflow-checks
handling, the per-entry result and the 4 GiB limit: facade buffers
double up to `u32::MAX` bytes, and a K output or argument that would
need 4 GiB or more stops at an assertion where Rust keeps allocating.
The `calls.rs` row records that routes are requested once per routing
call (Rust: one to four times) and that the per-call table encoding
cost is not measured. The `strings.rs` and `lists.rs` rows note the
per-entry skips and the capped growth.

### The check

`./check.sh` exits 0 from a fresh `git clone` of
`lane/engine-core-eval` at a42cb3eccc. The only inputs were
`RUST_TREE` and the toolchain environment (`LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`); `check.sh`
and the oracle hold no lane paths. The run recorded `evidence.json`,
which is committed. Its main lines:

- `base vendored 007 newest 007 stale 0`
- `ce.lsrk: 96/96 passed`, `replay.lsrk: 571/571 passed`,
  `cases_test.lsrk: 82/82 passed` (shared rows), each on native -O3,
  ASan/UBSan and Pilot
- 39 of 39 injected faults refused
- `40527 vectors through the adapter`
- the each-binding, each-entry, stock and settings lines above

Two earlier full runs failed and were fixed before this one. The first
failed at `each.py` (five bindings and three entries survived), which
led to the three facade audit tests. The second failed at
`evidence.py`: a probe test file left in the scratch work tree by debugging
joined the facade's suite. `prepare.py` now empties the facade's
`tests/` directory before copying `abi.rs`.

Not tested: bash 3.2. No such shell is on this machine.

## Round 2 closed on compiler 335a4d45

This section closes the round 2 report (`AUDIT.md`, auditor fable,
laser 3b547634). Compiler updates 5 (91ed8193) and 6 (335a4d45) both
arrived during this work. The lane merged port/exact3 three times: at
74a884c05 in a89df2f6f, at 513a16a27 (holding 91ed8193) in 71b31ae42,
and again for 335a4d45 in 79b58d027. No merge touched this crate. The
vendored base equals snapshot 006, the newest, byte for byte;
`oracle/base.py` checks all 14 files in the check. The K built
unchanged under both compilers. Update 5 moved the Lean totals; update 6
left them equal. `oracle/proof-baseline.json` is recorded from an
independent build in a clean clone each time.

### W1: every wide public field

K carries every `usize` public field of `Step`, `Trap`, `QuestionSite`
and `ReadSite` at full width: `Step.pc`; the `pc` of every trap variant;
`Arity.expected`; `NonFiniteSourceArgument.pc` and `.argument`;
`SlotValue.slot`; `QuestionSite::Argument`; `ReadSite::Resource`. The
adapter's `narrow` panic is gone. The repair is commit c9f324344, with
its tests in 31ebaebfb (they failed on the old facade first).
`audit_wide_fields` covers the three reported bodies and every trap
variant at 2^32-2, 2^32-1, 2^32, 2^32+1, usize::MAX-1 and usize::MAX.
It records construction, Debug, both messages, refusal, constraint and a
nested request, with caught panics. The check runs the test against the
reference crate and the K-backed facade and requires the two 180-row
traces to be byte-identical (`cmp reference-fields linked-fields` in
`check.sh`). Panics in the trace occur only where Rust itself panics,
for example on an out-of-plan resource index. A 4 GiB body was not
lowered; the fields were set directly, as in the report.

### G1 to G7

| Finding | Check that now covers it |
|---|---|
| G1 (N2) | `test_ce_validation_limit` in K; `audit_string_limit` against Rust at 0, 2^26-1, 2^26 and 2^26+1 bytes, capture both ways. `oracle/guards.py` replays N2 in the check and requires `test_ce_validation_limit` to refuse it. |
| G2 (N5) | `test_ce_schema_controls` refuses each raw byte 0 to 31 and accepts space. The generated `native_props` sweep includes raw U+001F. guards.py replays N5. |
| G3 (N6) | `test_ce_iso_months` sends November 30 and 31 through the formatter; `audit_date_month_ends` compares every 30-day month with Rust. A new million-input date sweep, below, also covers this reader. guards.py replays N6. |
| G4 (N12) | Not equivalent. `test_ce_quadratic_storage` separates CE_SPACE at the limit from CE_LONG past it. guards.py replays N12. |
| G5 | `audit_access_guard` requires the K refusal at index 1 of 1, 2^32 and u64::MAX. The skip-K control requires that test to fail with "missing access refusal". |
| G6 | `audit_recursive_validation` pairs every valid depth 0 to 130 with an invalid leaf; the skip-K control requires it to fail with "recursive mismatch". |
| G7 | The Lean totals come from `oracle/proofs.py` reading the native and wasm build logs. They are compared with a baseline recorded from an independent build. Fault and guard counts come from the edit lists the check actually ran. |

`oracle/adapter/control.sh` had never run end to end after the G5 and
G6 changes. In a clean clone it stopped with `specification
exact-core-eval is ambiguous`: the adapter workspace holds both the
facade (0.1.1) and the reference crate (0.1.0). It now names
`exact-core-eval@0.1.1` (9e59789a3). With all 239 bindings returning
zero, the three named tests fail, each with its own diagnostic.

### Mutation samples

`kmutate` ran once on every implementation file (seed 1, 12 edits per
file, 19 files and the route codec), with `oracle/km.py` as the
command: join, embedded K tests and replay of the committed vectors.
The declarations and generated escape ranges have no eligible edits.
Bounds and callback were rerun after the compiler changed under the
run, so every row comes from 91ed8193. Seed 1 gave 240 edits: 222
refused and 18 survived. A second sample (seed 2) on the five files
that had survivors gave 60 edits: 47 refused and 13 survived. All 300
are in `mutation-results.tsv` with exact columns, rebuilt by
`oracle/ledger.py`. Of the 31 survivors, 27 are now refused. The other
4 are the equivalent edits argued in `mutation-survivors.tsv`.

| Survivors | What now refuses them |
|---|---|
| callback 12, 24, 49 | `test_ce_callback_exact_words`, `test_ce_callback_exact_frame` (exact-fit word loans and the empty-stack check of opcode 37) |
| expressions 40, 123, 124 | `test_ce_dup_bounds`, `test_ce_same_identity` (Value::same rules: identity for options, lists, records and heap strings) |
| expressions 100, 233 | new Rust vectors: text operands for every opcode 15 to 26 (group 2) |
| expressions 118 | `test_ce_equal_validates_both` |
| lib 4 | `test_ce_merge_table`: the full `Demand::merge` table printed by the Rust crate |
| lib 158, 172, 180, 192 | `test_ce_drive_finished`, `test_ce_drive_replies`, `test_ce_drive_delegated_redirect` |
| lib 215, 230, 265, 272, 274 | `test_ce_rebase_bounds`, `test_ce_short_writers`; every comparison on line 272 tested |
| traps 53, 56 | new Rust trap vectors: every leaf, including codes 21 to 25, under every reader site and question, as message and request (group 23) |
| traps 4, 17, 86, 91, 155, 174, 179, 193 | `test_ce_site_and_constraint`, `test_ce_short_writers`, `test_ce_nested_binding_debug`, `test_ce_debug_short_escapes`, `test_ce_request_prefix_and_context` |
| wire 118 | `test_ce_link_error_text` |

Where a K test states an expected text or table, the value was printed
by the pinned Rust crate (`Demand::merge`, nested Debug, constraint keys,
RangeCount Debug). New vectors are produced by `oracle/harvest.rs` from
the Rust crate and replayed in K. The corpus is 33,688 rows (26,944
before).

### Generated inputs (R11)

The check now also compares `calendarDiff` and `formatDate` with Rust on
a million generated date strings: boundary fields, wrong separators,
non-ASCII digits, truncation and extra suffixes. There were 0
differences, 662,897 refusals, 160,919 calendarDiff answers and 176,184
formatDate answers. `evidence.py` requires the section. The other
million-input sweeps are unchanged: angles, every scalar, wire bodies,
parseNumber and native_props.

### Coverage

The four rows lowered for this report (`format/mod.rs`, `lib.rs`,
`native_props.rs`, `strings.rs`) are complete again, each naming its
closing check. The coordinator records `lib.rs` as partial until its
own narrow check of W1. The lane row states what the lane observed.

## Round 2 work in progress on compiler 9d7587d8

The starting revision was 2877808a9. I merged port/exact3 at 49a000de2
and lowered four rows in c2889d161. The vendored text file was refreshed
from snapshot 006 with no byte change. The check verifies all 14 files.

### W1. Public positions and indices

I added the reference and adapter tests in 31ebaebfb before changing K.
Both tests passed on Rust and both failed on the old adapter with
`portable word overflow`. The first traces differed on 124 of 180 rows.

The adapter now passes a full position alongside each dispatch pair.
K retains it across host calls, delegated handlers and callback suspension.
Marker lookup uses the wire offset's low 32 bits, while the bind lookup
uses the full position. The actual handler determines how a `Step.operand`
is used. A caller can change it independently of `Step.run`. Call arity
comes from K's roster, including when passing arguments to geometry.

K also consumes four u64 words per trap or context row. This preserves
every PC, optional PC presence, `Arity.expected`,
`NonFiniteSourceArgument.argument`, `SlotValue.slot`,
`QuestionSite::Argument` and `ReadSite::Resource`. An out-of-range
plan lookup still panics when Rust needs the name. A nested Debug
representation needs only the index. K signals overflow for the debug
panic on one-based argument numbers and wraps in release.

`audit_wide_fields` runs the three reported bodies and 27 trap shapes
at 2^32−2, 2^32−1, 2^32, 2^32+1, usize::MAX−1 and usize::MAX.
The check compares reference and linked traces byte for byte, including
construction, Debug, both messages, refusal, constraint, nested contexts
and caught panics. `audit_wide_dispatch`, `audit_wide_operands` and
`scope_calls_and_redirects` cover delegation, markers, lists, property
pairs, jumps, calls and local reads. K tests in `review_test.lsrk` also
exercise diagnostics, saved positions and destinations. I set public
fields directly. I did not lower a 4 GiB body.

### Guard and evidence gaps

| Finding | Change and check |
|---|---|
| G1, N2 | `test_ce_validation_limit` checks three length headers around the 64 MiB boundary. `audit_string_limit` passes real strings at 0, 67,108,863, 67,108,864 and 67,108,865 bytes with capture both ways. |
| G2, N5 | `test_ce_schema_controls` rejects each unescaped byte 0 through 31 and accepts space in both reader modes. It decodes escaped U+001F. The generated schema comparison includes raw U+001F and space. |
| G3, N6 | `test_ce_iso_months` sends November 30 and 31 through the formatter. `audit_date_month_ends` checks all four 30-day months and December against Rust. November 31 yields an empty string. |
| G4, N12 | `test_ce_quadratic_storage` distinguishes this edit. With input `ab`, empty needle, replacement `$'` and a one-byte destination, limit 3 reaches CE_SPACE and limit 2 returns CE_LONG. The mutant returns CE_LONG at equality. |
| G5 | `audit_access_guard` checks the K refusal before a Rust slice access could mask a skipped guard. It requires success at index 0 of 1 and refusal at 1, 2^32 and u64::MAX. |
| G6 | `audit_recursive_validation` checks an invalid leaf alongside the valid value at every depth 0 through 130 for lists and options. The skipped-binding control requires this failure, the access failure and the ordering failure, each with its own diagnostic. |
| G7 | `oracle/proofs.py` reads native and Wasm logs and compares them with an independent build recorded in `oracle/proof-baseline.json`. `oracle/evidence.py` compares measured fault and guard results with the actual edit lists. It also checks test names and both public-field traces. |

`oracle/guards.py` now reproduces N2, N5, N6 and N12 in addition to
M1 through M12 from the earlier audit. Each of the four new edits
failed its named K test when run independently.

## Earlier reviews on compiler 2f0700f0

Both reviews audited the earlier port. The second review uses different
finding numbers. The table maps them to the same changes. Before editing
the K implementations I ran eight new regressions from
`oracle/adapter/abi.rs` at 1c75565a9. All eight passed against the pinned
Rust evaluator. The old K facade reported `0 passed; 8 failed`. The
disputed coverage rows were lowered at 608299fd2.

| First audit | Second audit | Change and regression check |
|---|---|---|
| F1 | F1 | Removed the private argument reduction. `ce_math` calls snapshot 006 `base_sin` and `base_cos`. `audit_large_angles` checks sine bits for inputs 0x444b1ae4d6e2ef51 and 0xd1b0f287ca1d5254, and cosine for 0x4735732e8c3a1f79. `oracle/sweep.rs` compares a million inputs per function to the same libm 0.2.16 dependency used by Rust. |
| | F2 | Replaced stale text data with the pinned Unicode 18 case mappings. `audit_case` covers U+A7DD, U+0277, U+1DF40 and U+1DF41. The native sweep checks both directions on all 1,112,064 Unicode scalars. |
| | F3 | K emits Rust Debug escapes for nonprinting characters and combining marks. `oracle/debug_table.rs` derives the additional ranges absent from base from the pinned Rust toolchain. `debug_ranges.lsrk` is committed and compared with fresh output. `audit_debug` includes the reported sequence in a derive request. The scalar sweep compares the quoted strings with Rust Debug. |
| | F4 | `ce_check_value` and `ce_untyped` walk caller-supplied storage. The adapter grows it and retries CE_WORDS. `audit_nested_json` and `audit_recursive_validation` cover lists and options through depth 130. K tests cover a short loan and an exactly sufficient one. Value measurement still enforces Rust's actual depth limit. |
| | F5 | `ce_size` measures children before combining with their parent. Failed child measurement leaves the parent alone. An oversized leaf commits the failed addition and wrapped remaining counts. K signals exhausted capacity for the debug panic. `audit_leaf_budget` uses a 67,108,865-byte string. `test_ce_size_boundaries` checks exact limits, saturation and depth precedence. |
| F3 | F6 | Trap code 25 carries an absent PC. Code 21 carries both halves of a present PC. `audit_pc` checks both public messages for None, Some(4294967295) and Some(usize::MAX). |
| F4 | F7 | K reports the width of the next atomic operand. The adapter requests that many bytes at once from Reader. `audit_instruction` includes [0, 0] and partial later operands. `audit_reader_matrix` checks all 9,216 opcode, length and fill combinations. The native sweep also compares cursor position. |
| F2 | F8 | The full check rebuilds twelve independent edits in private copies. Each must fail a named K test or a corpus row. See the results below. Added generated comparisons, a skip-K control and proof count checks. |
| F5 | F8 | `oracle/evidence.py` requires a successful verification line, matching native and Wasm proof totals, approval floors, and the recorded residual and emitted check counts for both modules. The seeded edits are stored individually. The former private trig implementation is gone. |

### Independent edits

`python3 oracle/guards.py` runs the second report's edits through the
same embedded-test and committed-vector runner as the seed campaign.
Compilation errors and timeouts fail this check. Synthetic length headers
test the concatenation and call limits before the payload copy. A short
destination at the limit must give the storage result, while exceeding
the limit by one must give the semantic error.

| Edit | Observation that rejects it |
|---|---|
| M1 byte limit, M11 byte saturation | test_ce_size_boundaries |
| M2 node limit | test_ce_empty_size |
| M3 concatenation, M12 string call | test_ce_concat_limit |
| M4 callback fuel | test_ce_callback_fuel |
| M5 UTC offset | test_ce_wall_endpoints |
| M6 calendar subtraction | group 2 row 383 |
| M7 refusal kind | group 45 row 121 |
| M8 escape limit | test_ce_escape |
| M9 property length | group 41 row 9228 |
| M10 Send operand | test_ce_wire_endpoints |

The supplied first report contains the literal placeholder
`FILL_MUTATION_TABLE`. Its nine accepted edits cannot be identified
individually from that file. The angle and PC examples elsewhere in its
text and the second review identify the numerical regressions. I also
tested both sides of branch destinations, subframe cuts, recursion and
iteration counters, word loans, committed counters, type bounds and
refusal paths. I cannot claim an exact rerun of the missing table.

The fresh `kmutate` run used seed 1 and up to 12 changes per file.
All 22 unchanged copies passed. The declarations and generated escape
data have no eligible edits. The other 20 files yielded 240 edits, with
203 initially refused, 37 accepted and zero timeouts. Rebuilding the 37
against the expanded suite rejected 33. The remaining four have
individual equivalence arguments in `mutation-survivors.tsv`.
`mutation-results.tsv` records line and column, the original and
replacement text and both outcomes. The final classification retains
the initial refusals and updates each retested survivor. This is a
sample of local implementations and the modified route codec. Unmodified
upstream dependencies are outside this sample.

### Reproduction and ownership

Run `./check.sh build` with the tools described in README.md and no
Rust source tree. The K inputs include all tables and snapshot 006.
Run `./check.sh` with RUST_TREE set for the reference and adapter.
The script writes evidence only after every stage succeeds. It records
the compiler pin from the environment, rustc version, platform, vectors,
sweep counts, verification totals and linked test counts.

The generated native comparisons include a million inputs each for
instruction decoding, lowering, linked bodies, UTF-8 validation,
parseNumber and native properties. They exercise both results and
refusals. NaN results compare by class. Other floating results retain
all bits, including the sign of zero. The Rust evaluator already uses
libm, so no platform-math reference is substituted.

In the negative control the generated Rust bindings return defaults.
The facade must compile and fail `audit_live_order` on the expected
strict ordering assertion. Integration then regenerates the real
bindings and runs the original tests and observation workload. Rust
supplies ABI conversions, borrowed data and storage, the original Scope
and host effects, Reader cursor access and link symbols. Route metadata
is packed into the dependency's declared table layout. K selects,
validates, resolves, formats and evaluates. No serde derive implements
evaluator behavior in the adapter.

The Linux x86-64 archive run on compiler 2f0700f0 passed the full check,
including all 56 linked tests and 26,944 runtime comparisons. No file
changed in the archive. The build-only archive also passed without a Rust
tree. The measured counts and commands are in [evidence.json](evidence.json).
The coverage ledger stops at rung 3 pending the coordinator's review.
