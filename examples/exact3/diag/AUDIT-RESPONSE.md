# Response to the independent diagnostic audit

## Round 4 at compiler 3214567e

The audited tree was aa4e82d684. Commit d3099c2ebc lowered the build
row to partial. Commit 6b134b535c added the Rust witnesses before the K
changes. All ten new tests failed against the old implementation, while
the original 432 passed. The fixes are in f93b12d1f4 and 8c58693842.

### DG-1. PathBuf ordering

`trees.lsrk` now sorts the original relative paths before converting
them to text. For normal components obtained from read_dir, a separator
ends a component and therefore precedes any further byte of that
component. Other users of the general byte comparator retain byte order.
The iterative merge uses the existing node links and O(n log n) path
comparisons. It rejects identical raw paths but retains distinct paths
with equal displayed names.

`fixture_paths` in oracle/vectors.rs invokes Rust PathBuf::cmp. Vectors
341–345 cover a/b.rs versus a.rs, src/lib.rs versus src-old.txt, both
orders of the four x paths and a nested component. Payloads identify
their original paths. Vectors 348 and 349 cover backslashes, prefix
lengths and interleaving. The integration control builds a disposable
tree with the stock builder and the actual Cargo adapter and compares
the ordered FixtureFile paths from catalog.rs. It requires src/lib.rs
before src-old.txt. Both separator directions have a named fault.

### DG-2. Build reply use and F2

The test bindings retain the bytes actually returned by the K operations
for ids.rs, catalog.rs and applicability.txt. After the adapter finishes,
`build_probe.rs` compares each published file to those bytes. The F2
control runs the unmodified Rust builder in the same output directory.
The control only succeeds if this overwrite triggers the specific
discarded-output assertion. Ordinary builds must pass that assertion.

The operation list comes from the adapter's invocations. The separate
`build_checks.py` run substitutes a reply after the real call at each
of the eleven operations. Empty tree or presence replies for 21, 25,
43, 44 and 45 must report the missing fixture. An altered schedule at
24 must select the smaller tree. Substitutes at 26, 27 and 41 must
appear on disk. Substitutes at 28 and 42 must exit with the exact
diagnostic. An untested operation fails the check. The runtime probe
also compares its observed operation mask against the substitutions.
The evidence records both sets.

### DG-3. Non-UTF-8 names

The directory reply and queue carry raw bytes. The Unix host borrows
them as an OsStr for filesystem calls. K applies UTF-8 replacement to
the final display text, including truncated scalar prefixes. Vectors
346, 347 and 350 cover bad FF, distinct names collapsing to U+FFFD and
a raw directory prefix. The old private assertions that required a
refusal for FF now require the exact output. Short-buffer tests check
all capacities below the required size and the exact fit.

The stock build script names fixture files without reading their contents.
The adapter now does the same. The real filesystem case runs wherever
the host accepts the byte name. This macOS volume returned EILSEQ
(errno 92) when creating it. The unconditional byte vectors use Unix
OsStr and PathBuf without going through that filesystem restriction.
For an invalid byte in an include path, both builders emit the lossy
spelling. Compilation can subsequently fail if that spelling is absent.

### Other review checks

The newest published base snapshot is 007. The stale list predates
the adoption here. Refreshing the listed files changed no bytes. The
check verifies the latest snapshot by content. Reply buffers now grow
up to u32::MAX, with arithmetic tests on either side of the last doubling.
Caller storage and representable slice lengths still limit the port.
The public serde visitor issue remains in the partial library row.

### Round 4 verification

The clean archive passed 444 native and Wasm tests, 42 named fault
checks, 36 shared tests and 22 integration tests. The stock-overwrite
control and all 11 build and 25 runtime operation substitutions passed.
`oracle/order.rs` generates one million comparisons each for raw path
ordering and directory replies. It checks the position of each file's
payload, invalid UTF-8 subsequences and shared prefixes against Rust.

The five edited K files received 40 sampled faults each. The focused
Wasm pass ran first and only its survivors went to full Wasm replay.
Together those stages caught 194. The additional private tests in
oracle/round4/witness.lsrk refused four more in isolation. They
exercise directory prefix and separator capacity, the spelling of
unlisted fixtures, and rejection of invalid JSON and typed render
inputs. The unmodified witnesses also pass on the three native arms.
The two equivalent catalogue checks at api_dg.lsrk lines 50 and 68
are explained in mutation-survivors.tsv. No timeout receives credit.

The original samples and hashes are in oracle/round4. The checks
verify the joined K inputs, private tests, committed vectors, replay
scripts, vendored code, sample results and compiler pin. The extra
witnesses have separate hashes so the original sweeps remain
reproducible. The full check runs the unchanged witnesses and checks
the recorded outcomes. To repeat the individual survivor checks,
run `python3 oracle/sweep.py --record` on a disposable copy with the
compiler environment and TMPDIR set.

## Round 3 at compiler 9d7587d8

### DG-A. Default Wasm stack and check duration

The standalone release build initially refused a 65,696-byte frame
in dg_catalog on the default 65,536-byte stack. K now reads the
immutable catalogue from compact frames and indexes them in the
caller's node and byte slices. The check regenerates the frames from
the pinned TOML input with dg_compile operation 16 and byte-compares
them with DG_ROWS. The committed constant permits a K-only build.
The dynamic build still parses the supplied TOML file. Runtime lookups
no longer parse the whole document on each generated input.

Both the standalone port and Wasm test module are built without a
stack override. The Wasm host lends scratch to the four large test
helpers through slice arguments. The native runner uses the same
test bodies with local buffers. Private tests exercise the exact
capacity boundary, malformed frames and short storage. The optional
instrumented trace still uses local buffers with an enlarged stack.

### DG-B. File endings

The named file_crlf mutation changes the remaining-length comparison
from greater than one to greater than two. Its witness is vector 250,
a file p containing only CRLF. Other cases include just CR, just LF,
text ending in CRLF, text after CRLF and a second CR before the pair.
The generator deliberately cycles through these endings. For D10,
replay now checks form feed supplied with both JSON spellings as well
as carriage return. The remaining audited diagnostic faults already
failed replay.

### PT-A and PT-C. Shared findings

Both vendor trees are checked against snapshot 006, including the
previously unchecked TOML reader. test_dg_conversion_precedence checks
a later key that sorts first with two oversized integers. Build I/O
and general syntax and schema diagnostics remain partial.

The runtime adapter has both an operation-bit probe and a reply
substitution test across all 24 entries. A scratch copy called K for
Entry::diagnostic but returned the Rust decoding of the original
record. The substitution test alone failed. This closes the same
gap as F1b. The six build operation checks still measure calls. Rust
continues to own direct serde traits and typed transport for the eleven
public types listed under DG-1. The library row stays partial.

## Round 3 verification

The clean source archive at 60711c986 passed 16 Rust tests and
regenerated 276 vectors byte for byte. All 315 tests passed on
native O3, ASan/UBSan, Pilot and Wasm with zero Pilot fuel exhaustions.
Lean approved 1,264 of 2,619 sites on each target. All 35 named
faults were refused. The check matched 24 million generated cases.
The archive file hashes and modification times were unchanged.

All 22 integration tests passed, including both adapter probes and
the four exact-op tests. The check exited 0. The default-stack release
builds passed for both the runtime port and the hosted replay. D6 and
D10 separately failed Wasm vectors 250 and 256 in scratch copies.

The new search in `oracle/round3-faults.tsv` supplements the earlier
per-file campaign. Of 120 faults, 117 were refused and three were
equivalent. A successful reader always produces a root, the immutable
catalogue fits its ID budget, and a bad initial length frame would
still fail the integer parser on empty input. See
`mutation-survivors.tsv` for the individual sites. No timeout occurred.

# Earlier audit and historical check results

## DG-1. Rust serde remains in the interface

`diag/src/lib.rs` is partial. The Rust adapter keeps Serialize and
Deserialize on Class, Severity, Range, Related, HostFact, Applicability,
Fix, Action, FileEdit, Replacement and Diagnostic. Direct serde callers
use those Rust implementations. Rust also serializes typed arguments
and reconstructs typed results across the adapter boundary. K implements
its own record parser, validation, canonical encoding and builders.
The port makes no claim to replace the public serde traits.

`oracle/adapter/probe.rs` runs against the original crate at harvest
and against the adapter during integration. It compares the resulting
values and checks each call's operation bits. `oracle/observe.py`
instruments a scratch copy of the compiler bindings after FFI success.
In a scratch copy I repeated the reviewer's change to decode the record
directly with serde. The new test failed with `K bypassed in
entry.diagnostic()`. Separate early returns at all 24 runtime entries
failed this probe. The build also checks for K calls to preflight,
enumerate and order files, issue requests and emit both source files.

## DG-2. CRLF in a rendered message

The Rust vector for `line1\r\nline2` failed on the previous K code.
The new indentation routine compacts CRLF to LF before expanding each
line backwards. It preserves interior lone carriage returns and handles
a CR immediately before the renderer's ending LF. The tests include
consecutive blank lines, a buffer that fits exactly and one a byte short.
The indentation count is computed in u64 before narrowing.

## DG-3. Builder and render depth

Previously the external JSON recursion check also rejected transport
for an existing typed tree. Vectors for building and rendering at
depths 63, 64 and 70 failed before the fix. Typed operations 3 and 30
through 37 now bypass that JSON-specific cap. The adapter disables
serde_json's recursion check only for K's typed builder replies.
The comparison at depth 62 still succeeds and the external record
parser still refuses depths 63, 64 and 70 like Rust. The adapter test
also builds the chain one level at a time and compares the results with
unmodified Rust. Available host stack, memory and u32 slice lengths
still bound very large trees. Each builder transports the full value,
so growing a chain one node at a time copies a quadratic total of bytes.

## DG-4. Accepted mutations

The named tests in `oracle/mutations.tsv` include these witnesses.

| Reviewer fault | Regression |
|---|---|
| D1, multiline opening newline | A multiline TOML title loses its initial newline. |
| D5, tab quoting | Canonical JSON distinguishes horizontal tab from vertical tab. |
| D6, surrogate bound | The low surrogate DFFF is accepted in a valid pair. |
| D7, lossy UTF-8 | ED A0 80 exercises the first forbidden surrogate sequence. |

CRLF, builder depth and renderer depth also have named faults. The
unchanged suite runs first. For each named mutation, `oracle/mutate.py`
then compiles just its assigned test and requires an assertion failure.
A failure in another test cannot satisfy this check.

## DG-5. Generated inputs

`bash check.sh` runs `oracle/tables.rs` and `oracle/generate.rs` natively.
Both use seed `6a09e667f3bcc909` and report the first mismatching case.
The table comparison uses the unchanged serde declarations extracted
from the pinned build script. It compares acceptance and refusal for
one million generated tables. The separate fixed build vectors run
the original build script and check semantic error text and ordering.
General TOML syntax and serde field diagnostics remain partial, as do
physical directory enumeration, file reads and writing emitted sources.

The record generator varies nested consequences, fields, escapes,
invalid records, byte tags, UTF-8 boundaries, line endings, paths,
offsets up to usize::MAX, overlapping replacements and read errors.
It compares the actual wire bytes and refusal statuses. Static fixture
views borrow a bounded backing allocation. See `evidence.json` for
the generated comparison counts and the replay and integration suites.

## Mutation search

The per-file search in `oracle/review-faults.tsv` sampled up to 40
faults per authored implementation file. It ran against committed
vectors with the Rust tree unset. It excludes immutable data, vendored
snapshots and the harness. Of 701 seeds across 19 files, 675 were
refused, seven timed out and 19 survived. The declaration file offered
zero candidates. The search used the final catalogue implementation
after extracting the indentation routine.

Eight survivors now fail the expanded tests. The tests exercise the
complete catalogue source request, negative integer limit, octal radix,
numeric separators, truncated escapes, form feed, TOML hex and CRLF.
When an operator occurred more than once on a line, I changed every
matching position separately. Two extra positions on the multiline
condition needed explicit lone CR and lone LF examples. The final
recheck caught all of them. The other eleven survivors are equivalent
as explained in `mutation-survivors.tsv`. The seven nonterminating
traversals receive no refusal credit. I separately omitted build
operation 28 in a scratch copy and observed the build guard fail.

## Observed rerun at compiler 9d7587d8

The clean macOS arm64 run regenerated 267 vectors. All 303 tests passed
on optimized native, ASan/UBSan, Pilot and Wasm. Pilot reported zero
fuel exhaustions. The 34 named faults were refused and the native
comparisons matched one million cases for each of 24 operations.
All 21 integrated tests passed, including the adapter probe and four
exact-op tests. The archive remained unchanged and the check exited 0.

Lean verified both targets with 1,220 of 2,460 sites approved on each.
Compared to Update 3, two new runtime overflow checks guard the limb
counts multiplied by 32 in the vendored number parser at lines 94
and 95. Two additions in the diagnostic row shape check now have
proofs. The net approval count is unchanged. The per-file mutation
campaign used 2f0700f0. I reran the follow-up faults on 9d7587d8.
