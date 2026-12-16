# Response to the independent piece-table audit

## Round 4 at compiler 3214567e

The audited tree was aa4e82d684. Commit d3099c2ebc lowered the library
row during the work. Commit 6b134b535c added the two missing witnesses.
Both refused the corresponding auditor mutations in isolated native
tests. Commit e867f3008d implements the new indexes and size checks.

### PT-1. Growth and path indexing

`pt_index` in rows.lsrk stably merges runs of length 1, 2, 4 and so on.
It links through slot 15 in the existing nodes. An equal right-hand
key marks the later entry in slot 11. Row parsing checks those marks
in original order after validating that row. This preserves the first
invalid path, malformed row or duplicate. Growth keys order by integer
bits, then by the normalized reason. Their original input order remains
available for retention tests. Both indexes take O(n log n) comparisons.
One lookup still walks the sorted path list.

The first implementation traversed the original growth chain starting
at the smallest sorted key. Vector 295 exposed the missed duplicate
before that key. The corrected check traverses the index links. Vectors
295–318 also exercise equal dates and strings, partial runs, reversed
paths, competing duplicates and malformed later rows. The release
harness in oracle/large.rs compares complete Rust and K-backed maps for
20,000 and 100,000 permuted rows and 20,000 equal-delta growths with
different reasons. It checks the full refusal after adding a duplicate.
The 100,000-row case now completes. See research.md for timings.

### PT-2. A table in place of an array of tables

Vector 287 passes `[piece]\npath = 'a'\n` to Rust validate and to K.
Both report `pieces.toml#piece[unknown]: use [[piece]] rows`. Named
mutation piece_table accepts tag 4 as if it were an array. The vector
refuses that change on the returned text.

### PT-3. Lower signed 128-bit boundary

Vector 288 uses `k = -170141183460469231731687303715884105728` in
piece a. It compares the entire Rust diagnostic including line 4,
column 5 and the i128 invalid-type reason. Named mutation min_i128
reduces the accepted magnitude by one. The resulting integer overflow
message fails the test. Vectors 289–294 cover both neighbours and
the unsigned 64-bit and 128-bit maxima and successors. The shared
diagnostic implementation itself needed no change.

### Other review checks

The mutation driver now selects the actual pt witness for each named
fault and requires exactly that compiled test to fail. This removes
the previous diagnostic prefix error. The adapter records the runtime
substitution mask. Scratch growth clamps each slice at its representable
size, including the last whole 16-word event. The stale list predates
snapshot 007 here. Refreshed copies matched and the check now compares
every vendored file against the newest snapshot. The existing comparison
of individual stock and adapted test outcomes remains in force.

### Round 4 verification

The clean archive passed 340 tests per native arm and on Wasm. It
refused all 25 named faults. Both stock and adapted integrations passed
45 tests and failed the same three governance checks. The parent check
returned 2 for those matched failures and the rows stay at rung 2.

Sampling covered the changed row code and the shared diagnostic formatter
whose vectors changed. Of 80 faults, 66 failed the original fast or full
Wasm replay. The other 14 received individual follow-up tests. The row
case inserts a growth before an equal tail. Retention must be true while
exact equality must be false. The TOML cases compare complete diagnostics
from Rust for dates, offsets, times, assignments, tables and radix or
overflow errors. A private guard test also calls the large-number
formatter with an out-of-base digit that the normal lexer would reject.

The extra K cases and the original Rust error extractor are in
oracle/round4. The follow-up runner uses the same committed pt_replay
helper and records each failed test name. The check verifies hashes of
the code, compiler pin, vendor files, replay inputs, samples and extra
cases, then runs the additional tests on the unmodified port. To repeat
the survivor checks, run `python3 oracle/sweep.py --record` in a disposable
copy with the compiler environment and TMPDIR set.

## Round 3 at compiler 9d7587d8

### PT-A. TOML conversion order and diagnostics

The former check covered only vendor/base. Both crates now compare
every vendored K module, including the reader and position code under
vendor/toml, with snapshot 006. Before the update, the twelve new
conversion witnesses (zero-based vectors 151 through 162) failed replay.
For B18 the first error moved from key z on line 1 to piece[first] on
line 4. B17 also needs a two-character span and the integer overflow
diagnostic for an empty radix prefix. The validator, limit map, transition
and both revision calls check the Rust answer. The octal and binary
forms have their own cases. The named fault is `empty_radix`.

The audit mentions B14 and B15 without the input or expected diagnostic.
Those case IDs remain unverified. Thirteen additional failing comparisons
led to fixes for bad radix digits, decimal fractions, unclosed strings
and arrays, boolean suffixes, Unicode columns, CRLF source lines and
quoted path spaces. The reader still gives a position without a complete
parser reason or highlight extent. General error rendering remains partial.

The typed ceiling call now passes key, parent, type and payload fields
directly, including growth order. The adapter no longer serializes a
Table to text. K links and checks the row. The generated comparison
checks both typed and textual paths against the original `ceiling`.
The former 13-words-per-input-byte allocation rejected sparse documents
above about 330 MB. The revised check bounds each input independently
and grows scratch when K asks. Arithmetic tests straddle the former
limit and the actual u32 boundary. A large comment and a long path
exercise sparse input and retries. Dense data can still exhaust the
event slice or host memory. Individual owner queries still replay the batch.

### PT-B. Blank reasons and other mutations

The named `blank_cr` and `blank_hair` mutations reproduce P1 and P2.
The replay includes CR, CRLF, U+2009, U+200A, U+200B, adjacent ASCII
controls and visible text on both the revision and growth paths.
The generated messages and growths vary whitespace. A separate native
comparison checks all 1,112,064 Unicode scalars against Rust trim.

P6 compares two bytes inside the branch where they already differ.
Changing greater-than to greater-than-or-equal is equivalent there.
P7 and P9 now have fixed witnesses for a closing raw string delimiter
with fewer, equal and extra hashes, and directory components shorter
than, equal to and longer than tests. The other sampled K faults
already failed replay. Private tests also exercise the precise boundary
between an error position and the next row, duplicate-key spacing,
and spaced or newline-separated array openings at the recursion limit.

### PT-C. Consuming a K answer

`oracle/owner.rs` checks both the unmodified answers and the operation
bits recorded after successful ABI calls. A separate pass makes the
instrumented binding replace a real reply with a different valid one.
Each public entry must propagate that change. In a scratch copy F1b
called K and then used the original Rust classification. The new pass
failed with `is_counted discarded K's result`. The earlier no-call probe
still checks F1. Production bindings do not include the substitutions.

### PT-D. Integration status

The check compares the names and results of every test and checks the
stock and adapted exits. The adapted source test retains its original
module path. Exit 2 identifies the known stock failures after all other
gates passed. A failed differential test or changed integration result
cannot publish that control match. Both raw exits remain in evidence.
Piece-table stays at rung 2.

## Round 3 verification

The clean source archive at a1c780f62 passed 6 Rust tests and
regenerated 232 vectors byte for byte. All 255 tests passed on
native O3, ASan/UBSan, Pilot and Wasm with zero Pilot fuel exhaustions.
Lean approved 877 of 1,707 sites on each target. All 23 named
faults were refused. The check matched 9 million generated cases.
The archive file hashes and modification times were unchanged.

A further one million typed tables and every Unicode scalar agreed.
Both stock and adapted integration passed 45 of 48, including all
six piece-table tests. Both returned 1. The check returned 2 after
verifying the control match. The failures were
`a_check_that_names_nothing_is_refused`, `every_tracked_path_is_governed`
and `every_header_parses`. Scratch evidence tests rejected a changed
failure on one side and an unknown failure on both sides.

The supplemental search in `oracle/round3-faults.tsv` sampled 160
mutations. It refused 155 immediately with no timeout. The five
survivors failed at all eight matching positions after adding tests
for row keys, separators before bad radix values, handled diagnostics
and the typed root storage limit. The end-of-input fix subsequently
added nine lines before two of those sites. The rerun used the shifted
positions. Two incomplete arrays with invalid digits now report an
unclosed array first. Closed arrays reach the digit error. The initial
intermediate API and parser search also had five survivors. Their six
operator positions all failed the final tests. Two non-advancing loops
in that earlier run timed out and receive no credit.

In separate scratch copies the P1, P2, P7 and P9 substitutions failed
Wasm vectors 163, 167, 191 and 187 respectively. Four further EOF,
spacing, array opener and comma faults also failed the checked replay.

# Earlier audit and historical check results

The earlier baseline was refuted. The claims from that round were recorded in
`coverage.csv`. The revision fixes cover PT-1 and the two depth cases
raised separately by the reviewer. General TOML error parity remains open.

## PT-1. A path containing byte 1

The Rust adapter used to unescape the no-owner field and then look up
that string as a path. When the table contained a real U+0001 path the
unowned query returned that path. The native reproduction failed with
`Some("\u{1}")` where Rust returned `None`. The adapter now tests for a
single raw 01 byte before unescaping. A real 01 byte is encoded as 02 31.

`oracle/owner.rs` links the adapter and the unmodified crate side by side.
It compares `unowned/file.rs`, the control-character path and a child
under that path. The committed operation 4 vector also checks the K wire
representation. The adapter replays a revision for each later owner query.

## PT-2. Fold boundary

For a ceiling of 10 and a credited growth of 2, new bases 11, 12 and
13 with empty growth cover both sides of equality. The K test receives
the Rust result for each. The named fault `fold_base_gt` changes the
comparison in `rows.lsrk` just as M6 did. It must fail compiled replay.
M1 is equivalent because CR and form feed are both whitespace at the
end of a source line. Its reason is in `mutation-survivors.tsv`.

## PT-3. Generated inputs and refusals

`bash check.sh` calls `oracle/run.sh`, which runs `oracle/generate.rs`
as part of the optimized native comparison. Each of nine operations gets
one million cases from seed `81bfe387129f45a1`. Paths, source tokens,
raw strings, nesting, growth folds, malformed rows, retirement and
message syntax vary. The comparison checks the status and exact bytes,
including failure order, maps and owners. Each iteration also runs a
valid revision for a lookup, even when another generated edit is refused.
The assertion reports the first discrepant input.

Case 320 exposed a multiline string containing consecutive carriage
returns before LF. The original K error truncated the source line and
reported the wrong reason. The new vectors failed first. The formatter now
keeps embedded CR and distinguishes an invalid CR from CRLF. The depth
vectors cover 79, 80, 81, 85 and 100 array levels. K now recognizes the
reader's recursion refusal for this sequence of array openers. Other
malformed TOML can still differ in its reason and highlight span. The
adapter also uses Rust to serialize an incoming `toml::Table` for
`ceiling`. Both remainders belong to the partial library row.

## Verification and limits

The adapter probe records a bit after a successful compiler-generated
FFI call and checks it separately for every runtime entry. In throwaway
copies I made each of the nine entries return early in turn. All failed,
including a constant true for `is_counted("src/lib.rs")`. The real
adapter and unmodified Rust are compared independently of this guard.

The event buffer needs 13 words per provisional event. The adapter
checks that 13 times the input byte sum plus its 128-byte allowance fits
a u32 word count. Larger requests can be refused before Rust would
refuse them. The native suite checks the largest accepted and first
rejected capacity calculations without allocating those buffers.
The Rust adapter owns the backing vectors, typed return values and
retained query inputs. K suballocates, scans, orders and checks the rows.

The check compares the test counts and failure names from the actual
stock and adapted exact-governs runs. It preserves a failing integration
exit status. See `evidence.json` for the host, compiler, replay and suite
results. No integration credit is claimed for this crate.

## Observed rerun at compiler 9d7587d8

A clean macOS arm64 archive regenerated 151 vectors. All 169 tests passed
on optimized native, ASan/UBSan, Pilot and Wasm. Lean verified both
targets with 797 of 1,480 sites approved. All 20 named faults failed
compiled tests and all nine generated million-case comparisons matched.

The per-file search at 2f0700f0 in `oracle/review-faults.tsv` seeded 303 faults
across the nine authored implementation files. The unchanged declaration
file offered zero candidates. There were 288 initial refusals, one
non-advancing scan timeout and 14 survivors. Six survivors now fail on
replay, including both equality positions on the CR diagnostic line.
Eight are equivalent as explained in `mutation-survivors.tsv`. No
timeout counts as a refusal. The search sampled up to 40 faults per
file. Vendored snapshots and the replay harness are outside this count.

The stock and adapted tests both passed 45 of 48. The failures were
`a_check_that_names_nothing_is_refused`, `every_tracked_path_is_governed`
and `every_header_parses`. The check exited 1 with the archive unchanged.

Update 4 left two additional checked multiplications in
`vendor/base/number.lsrk` at lines 94 and 95. They convert limb counts
to bit counts. Lean no longer establishes the upper bounds on n and m
at this point in `base_exact`. The 120-word backing arrays and runtime
checks remain. Both targets showed the same change. The 169-test
replay had zero Pilot fuel exhaustions.

The follow-up mutations were also rechecked at 9d7587d8. All matching
operator positions in the six non-equivalent survivors failed replay.
