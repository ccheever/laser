# Response to the independent diagnostic audit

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
