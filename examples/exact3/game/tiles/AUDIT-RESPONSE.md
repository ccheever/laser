# Response to the independent tiles audit

The first audit reviewed 57ddbe47c. Round two reviewed the fixes
through 183c98f92 and confirmed all five earlier findings were resolved.
The review found no output difference from Rust. Its remaining test,
vendoring and environment findings are addressed below. [Evidence](evidence.json)
records the local run and [coverage](coverage.csv) lists the supported
rung for each file.

## Second audit

### G1. Four surviving edits

I ran the four substitutions against the previous replay before adding
tests. The edited programs passed all their affected three-arm cases.
After the changes every one failed a test. All 18 second-round edits
and a second hit-limit fault are in [the mutation list](oracle/mutations.tsv).

| Edit | Old affected tests passing | New regression in [the K replay](oracle/replay.lsrk) |
|---|---:|---|
| A4, refuse the last hit early | 1/1 | test_last_listed_hit requests the final 11 words at 720,885, writes hit 65,536, checks its first and last words and refuses hit 65,537. |
| A7, count the exclusive right edge | 2/2 | test_exclusive_chunk_seams counts columns before, at and after x = 8, and at adjacent negative and zero seams. |
| A12, store the order tag as the key | 10/10 | test_sprite_order_key checks the first and last visible sprite with Key(-37), then reuses the buffer for Y and checks both keys are cleared. |
| A17, write a separator past capacity | 18/18 | test_separator_capacity spells two single-cell rows into one, two and three bytes. It checks the short-buffer code, the newline, untouched bytes beyond the window and the complete output. |

### G2. Vendoring

I refreshed the three named copies in collide and core and three more
in 2d that changed by merge 49a000de2. I compared the 61 game files to
that revision. All 14 base files, including the full libm group and
license, match snapshot 006. Tiles was absent from STALE-BASE.tsv.
The check now runs the published base verifier before joining. An
intentional edit to a scratch copy of text.lsrk failed that check.

### G3. Offline dependencies

The review machine lacked allocator-api2 0.2.22, needed by Cargo's
development targets. It is cached here. Replay can now link the stock
fixture with rustc using library artifacts identified by Cargo JSON.
The separate `./check.sh skips` command uses the same approach for all
three drivers and needs neither GPU test targets nor wasm-ld. These
commands leave the full unfiltered Cargo gate in place. The library-only
replay passed all 138 tests here and its bypass run detected 52 of 52,
including the eight example calls the reviewer could not test. Cargo's
normal and build dependency tree for those libraries excludes allocator-api2.

## First audit

## 1. Signed zeros in chunk reports

[The Rust producer](oracle/picture.rs) replaces the rectangles of two
real visible records with the audit input and calls stock chunk_report.
For the reported order the four observed result words in hexadecimal
are 80000000, 00000000, 00000000 and 80000000. Both zero orders failed on
the old gt_report in native, sanitizer and Pilot runs. The isolated run
passed four of six tests. The vectors preceded the fix in 2c0296739.

[gt_report](picture.lsrk) now takes the incoming value on an equal
minimum or maximum. The six test_rect_union cases also cover a leading
NaN, a trailing NaN, two NaNs and unequal finite bounds. NaN results are
compared by class and all other results by bits. Two deliberate faults
restore strict comparisons independently. Reharvesting on another
machine will expose any difference in the runtime tie rule.

## 2. Change detection, codecs and bypasses

Layer::changes no longer calls PagedMap::changes. The scratch engine
exposes physical keys, page size and shared-page identity. The host
passes both unshared page views to [gt_page](lib.lsrk). K compares
paired slots against canonical snapshots and emits candidates on either
side of a move. K heap-sorts signed key pairs in gt_resolve, removes
duplicates and compares values before reporting changed keys. Rust
dispatches the callback and accounts for inspected physical slots and
distinct candidate probes. The public chunk_map borrow still needs the
typed engine mirror. The mirror supplies no equality decision.

The [physical slot test](oracle/replay.lsrk) covers a moved but unchanged
key, an actual edit, addition, removal, empty pages, order, probe counts
and short buffers. The deliberate R9-A fault makes gt_changed report
every present pair as different. The unmodified rigid-source tests
exercise the engine probe budget.

Cell and Layer have no Data derive. [K codecs](save.lsrk) convert the
standalone cell and keyed chunk payloads, validate key order, hash the
entries and project both differing values. The host supplies engine
reflection, field locations for older schemas, count framing, reader
offsets and presentation of PagedDifference. The stock transcript includes
a save with the flags field moved before the tile number in every cell.

[The skip check](oracle/skips.py) compares a second scratch build to the
stock [witness](oracle/witness.rs), fixture output and arrival results
before introducing faults. It checks the calls in the adapter and two
example drivers against a [committed inventory](oracle/skips.tsv).
It then disables each entry individually, including gt_page, gt_resolve
and gt_get. A missing call, unreachable skip or unchanged successful
result fails the check. The ordinary integration run uses unmodified
tests and unmodified bindings.

## 3. Independent mutations and guard coverage

All ten substitutions are in [the deliberate fault list](oracle/mutations.tsv).
Each must cause a test failure in the affected three-arm suite. A build
error alone does not count. The tests are either [stock vectors](oracle/vectors.lsrk)
or [additional K checks](oracle/replay.lsrk).

| Fault | Regression |
|---|---|
| M1, stale final word | test_insert_before_last_slot writes (15,7) then (0,0) and reads (7,7) plus both original positions. |
| M2, checked digest sum | test_wrapping_page_hash checks each prefix of four chunks at x = 0, 8, 16, 24. |
| M3, old NaN retained | test_rect_union_2 starts with four NaNs followed by finite coordinates. |
| M4, surrogate admitted | test_legend_edges checks both endpoints and their neighbours. |
| M5, malformed placement | test_short_and_stale_query rejects lengths 1 through 18 except the 17-word shape. |
| M6, stale slot 15 | The same test reuses a matching pair of negative cache tags and checks the fresh resolution. |
| M7, command capacity | test_short_sprite_commands tries 511 and 512 words. |
| M8, unaligned insertion | test_unaligned_insert rejects positions 1 through 65 and accepts 66. |
| M9, scan entry sign | The stock sweep and work vectors compare contact and scan counts. |
| M10, saved high byte | test_save_protocol and test_saved_chunks exercise nonzero high tile bits. |

The full check also runs kmutate on each of the ten implementation
files. Each unchanged copy must pass the committed suite. The changed
copy runs all tests that reach the edited declaration. The [ledger](mutation-survivors.tsv)
gives the equivalence argument for each surviving edit. The survey is
a sample, so it cannot establish exhaustive branch coverage.

## 4. Compiler identity and portability

[The driver](oracle/check.py) reads K_PIN or LASER_PIN from the
environment and never consults a pin file. It records the actual compiler
binary's SHA-256, checks it again at completion and records rustc --version.
Cargo artifact locations come from JSON messages. The wasm linker receives
one stack-size argument and symbol checks allow a Mach-O underscore.
The K build uses only committed inputs. See [reproduction](README.md#reproduction)
for the required environment and commands.

## 5. Generated differential inputs

[The generator](oracle/generated.rs) runs inside the full check and
separately with `./check.sh generated`. The seed is 8ecd375fa1432d59.
Each of one million text cases compares parse results or errors and
a spelling result. Cases include malformed UTF-8, varied line endings,
Unicode, control characters, empty rows, bad legends and extreme origins.
419,905 parses succeeded. Each of one million main save cases reaches
key admission and row decoding. 320,398 saves succeeded. An additional
125,000 inputs exercise short first records and malformed counts.
Successful saves compare every word and the digest. Failures compare
the complete engine error including its offset. One million standalone
cells round-trip and another million trials vary the byte length.
A mismatch prints the case and input.

## Vendored sources

The [join](modules) selects the unchanged base snapshot 006 text
declarations and the updated collision wide arithmetic. I checked the
original 64 vendored files at the first refresh, including the base
libm routines and license. No generated table is read from Rust at K
build time.

## Final local run

The full command used compiler 9d7587d8 and rustc 1.100.1. Lean
verified 197 functions and retained 577 runtime checks. Regenerating
the Rust vectors produced identical bytes. All 138 replay tests passed
on optimized native, ASan/UBSan, Pilot and wasm32. The generated
differential counts matched the first audit response.

All 111 deliberate faults failed tests. The runner requires an
unambiguous match in a local tile declaration. A short direction edit
had also matched the collision module and caused a build error. That
run was stopped, the edit was narrowed and the entire check was rerun.
The automatic survey refused 371 of 375 edits with no timeout. The
four equivalent survivors match the reviewed ledger. Both the full
and library-only builds detected all 52 early returns.

Stock and adapter agreed on all 180 named outcomes, with 179 passing
in each run. Both suites failed every_test_file_is_registered because
this host has Bun 1.3.14 and the workspace requires 1.4.5. Both Cargo
commands exited 101 and `./check.sh` exited 1. The [stock](oracle/stock-failures.txt)
and [adapter](oracle/adapter-failures.txt) diagnostics retain the error.
A separate comparison of the native harness listings found identical
names and source locations for 58 suite cases and four allocation
cases across all 15 files containing tests. That diagnostic leaves
the registration gate open. Coverage remains below rung 3.
