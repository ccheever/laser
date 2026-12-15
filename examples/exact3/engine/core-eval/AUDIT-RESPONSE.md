# Core evaluator audit response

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
