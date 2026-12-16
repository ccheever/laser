# Static web pages experiment

## What the checks establish

This is a partial port of three production files. [Evidence](evidence.json)
records both pins, the host and commands. Lean and residual check counts are reported separately for each target.
Residual checks remain in the executable. The checked release build still needs to validate the
borrowed slice bounds, especially in sorting and graph traversal.

| Input source | Count | What was compared |
|---|---:|---|
| Fragment mount ids | 397 | Original valid_root, fixture strings and boundaries |
| Script, label, path and link fragments | 96 | Pinned private leaves and independently assembled Rust expressions |
| Assigned test observations | 170 | Distinct inputs and answers from 4,663 logged calls, including 34 expression proofs |
| Cold URL admission | 60 | Six traces using the original KnownUrls::check and insert bodies |
| Generated id inputs | 1,000,000 | UTF-8 decoding plus valid_root against the native library |
| Generated URL grammar | 1,062,500 | Native comparisons on 1,000,000 UTF-8 strings and rejection of 62,500 ill-formed inputs |
| Static argument packets | 1,062,500 | exact-plan returned 400,287 lists and 662,213 absent results. Every returned string and its order matched. |

The replay groups ids in sets of 20 and admissions by history. It runs
the committed fixtures, private tests, audit regressions and width test on native-o3, ASan/UBSan with
forced checks, Pilot and Wasm. The generated cases use
optimized native bindings. The four arms replay the committed vectors,
private tests and extracted width test. The grammar driver uses independent Rust
models for sorting, collision order, paths, escapes and capabilities.
Private name extraction and hook replacement come from the original
source. The admission fixture constructs the owner's starting state
directly to test duplicates, exhausted credit, an already exceeded limit
and retries. It compares the concrete count, remaining credit, seen
strings, committed prefix and error text at each step.

The stock full run uses the unchanged tree. A separate observer build
wraps selected Rust functions solely to record inputs and outputs. The
linked build uses the original test modules and files. It changes the
three implementations and adds a local path dependency for the K
archives, generated bindings and trace controls in scratch. The observer
packs expressions with the same code as the bridge. A packing error
can affect both. Equal authored names before a hash cannot distinguish
all internal indexes. Proof vectors therefore accept the indexes for
the same reported name. This is weaker than checking every internal id.

See [the report](REPORT.md) for measured suite totals. Each case from
four assigned files must have reference observations and successful K
calls in its own test thread. The trace counts each entry once per
thread. The four active pages.rs cases exercise other packages directly,
including 216 URL comparisons. A separate native location overlay
records every successful loc_call. The ignored publication runs
explicitly through both implementations.

The second audit led to removing decision models from decisions.rs.
The five extracted Rust groups and fixtures describe which external
facts are supplied. In 21,779 checks the original source supplies the
expected decision or an observable result of that decision. Individual
counts and hashes are in evidence.json.

## Mutations and misses

Each export has a default-return control and a targeted change in oracle/faults.py. A private
copy of the function is called from a copy of a passing test. The check
also changes the first-character rule and recreates nine changes from
the audit. See [the response](AUDIT-RESPONSE.md) for the direct Rust
comparators, negative adapter controls and integration exit checks.

The wider sample exposed gaps in invalid UTF-8, index bounds, initial
query marks, nested status edits, JSON error labels, two-route separators
and the host capability diagnostic. These now have replay cases.
The mutation driver uses the Rust-free Wasm replay in an isolated
copy. It does not run the million-case native generator for each edit.
The gate checks the literal edit, line and source against
[the equivalence ledger](mutation-survivors.tsv). An unlisted survivor,
timeout or missing result fails the check. The driver fingerprints the replay inputs and retains
40 current-pin outcomes per file. oracle/limits.py also replays the
actual sort loop initialization, condition and update at 3, 2^31 and
2^32−2 keys without materializing over 24 GiB of arrays.

## Ownership and cost

The base 007 copies provide scalar, text and UTF-8 checks, radix, digit
formatting and JSON quoting with their field and pull dependencies.
Local web_pages_table, span, compare and sort replace borrowed string
ordering and Rust sets with checked offsets and a stable merge. Equal
file names retain declaration order so that a collision commits the
same prefix. Continuity marks matches in sorted order and reports losses in original order. The private path,
slash and matches helpers preserve root, query, empty segment and
parameter distinctions. web_pages_write and quoted fill checked drafts.

The route and location production files in vendor/route are unchanged.
The route join follows the upstream recipe with the base scalar reader.
The records join uses the sibling graph with duplicate base exports made
private in scratch. The bridge uses the route K path and canonical
operations and records K diagnostic emission. The plan debug table
is copied unchanged and verified against Rust character escapes. The local reader
specializes the accepted wire language to one list of strings. It
returns spans directly into the argument bytes. A different tag,
truncation, invalid UTF-8 or trailing bytes yield an absent list.
K serializes exact_route::Table once per expansion from borrowed fields.
Each path request still copies table bytes per slug. A K hash index
handles duplicate admission before checking credit. Its first use and
each growth rebuild validate the entire packed table.

K owns the patch and head helper bytes, ancestor and arm dependency
walk, URL credit and the commit of the new offset and data. Rust
reserves storage and still boots and walks nodes. K advances the
document queue, rejects stale serials, orders row drafts and matches
status keys. K loads the shared WebFile map, edits direct children of the route array
and reserializes through base JSON. The adapter converts the manifest,
returns the Vec visitor error for a wrong root and supplies engine
services.
The resource writer owns script sanitization and title quoting. The static bridge retains plan iteration,
publication vectors, projection error conversion, region selection and markup calls.

K computes the slot/action fixed point including mutation continuations
and timer effects. The expression walker has a root frame plus one per
slot and a cycle mark for each initializer. It checks resources, mutations,
ordered slot reads and URL reads in that order. Rust retains the
source map, active opcode reader, snapshot, evaluator, phase sequencing
and Scope. The routespec K analyzer supplies scoped URL reads. K drives
navigation in owner and target order, selects shell destinations and
resolves duplicate filenames. Rust constructs the final map and
serializes NodeLocation, SlotReason, LinkEffect and Reason. Packing every slot
initializer for each expression and testing all gates can do extra work
relative to short-circuiting in Rust. The bridge is substantial. The
missing sibling services are listed in [the blocker report](BLOCKERS.md).

## Scale and benchmarking

At 5,000, 20,000 and 40,000 old URLs with the same current keys both
implementations reported zero losses. At 40,000 keys the K call took
11.0 ms and the Rust comparison took 5.0 ms. Adding 4,096 new keys
after 200,000 existing entries, two duplicate checks and one limit
refusal took 13.5 ms in K and 1.1 ms in Rust. These times include the
first index build in K. They measure calls on a shared machine under
load. Use the input sizes and results in evidence.json to reproduce
the comparison.

### Benchmark and authoring

The [raw baseline](oracle/baseline.txt) measures 11 alternating pairs of
300,000 fragment id validations over the same 12 strings. Median elapsed
times were 2,194,833 ns in Rust and 893,208 ns through the K binding.
Every checksum was 175,000. Neither predicate allocates heap storage or
retains state. The combined benchmark process peaked at 2,129,920 bytes
RSS in a fresh run, including the driver and startup. This does not
measure peak memory of a site build or isolate per-language RSS.
The shared host, tiny repeated input set and differing inlining
opportunities limit the usefulness of the timing.

The previous harness looked for a Lean text banner. It now verifies
the JSON counters on each target. The SDK 27 TAPI, ordered named
arguments and slot-table friction are recorded in BLOCKERS.md. Cargo
once linked old objects when passed a library search path alone. A
scratch path dependency now tracks every archive and its bindings.
Early observer attempts needed a String annotation, explicit Rows.iter()
and a trace match after the successful generated status check. The
parser now reads each Cargo target's final parent result, excluding
nested subprocess tests such as std_site.

## Compiler and oracle audit

The Update 7 pin in the environment was used for both target builds.
The joined K check rejects duplicate declarations and the compiler
rejects unknown names. Both dynamic eq_at uses are length guarded.
The tests compare same-length mismatches, shorter slices, empty slices
and a same-size invalid route error prefix. The production files use no
f32 arithmetic, signed 64-bit slices, large fixed arrays or escaping arena loans.
WebSpan comes from the shared types import. The tagged navigation
request stays private to the group.

Selecting serde_json directly as a Cargo package enabled preserve_order
from unrelated workspace consumers and changed the request bytes.
Selecting exact-diag, exact-route and exact-plan reproduces the web sorted-map
encoding. The check asserts that feature choice and discovers rlibs
from compiler-artifact messages. The standalone driver uses panic=abort
to agree with the release profile. The generated packet tests mutate
tags, lengths, truncation, text bytes and trailing data. The URL model
also compares quoted JSON, refusal envelopes, rows and ordered prefixes
with serde_json. These are native stress comparisons. Fixed records and
guard cases have the multi-target replay. No claim is made for all
possible typed plans, all errors, independent proof packing or full
site peak memory.

A build-script cache hit across scratch checkouts linked the wrong
archives even after the path dependency was introduced. The bridge
package now includes a digest of the library bytes and directory in
its version. The joined runs confirmed successful calls to the new
segment reader and to web_url_inputs_read. See BLOCKERS.md for the
three remaining provider requests and their executable examples.

## Storage changes on Update 6

The permutation and temporary merge buffer are K arenas. Enumeration
and last-writer selection return only the published indexes. A collision
call returns the prefix count without borrowing output storage.
The proof owns a private arena of (code, position) continuations and a
byte mark per slot. A 96-slot chain forces growth and checks unwind,
a late URL refusal and invalid read bounds. Every push is checked.
K regenerates consecutive head filenames from the first document
index and emits the reverse prefix directly from URL spans. There is
no Rust vector of draft JSON rows. The new cross-file record support
does not supply the engine boot, evaluator or markup providers. Their
remaining Rust ownership is recorded separately in BLOCKERS.md.

An earlier integrated run and a later differential run used different
compiler pins. The evidence check detected the difference. Both the
Rust reference and the linked comparison were repeated on Update 6.

## Reference variation on Update 6

The earlier stock mechanism matrix reported a BadColor diagnostic for
head+design-mode. Running the same binary with that test selected
produced 2,694 accepted cases of 2,701 and passed. See the
[standalone log](oracle/stock-matrix-repeat.txt). The repeat does not
identify the cause. The report records the latest run independently.

## Update 7 matrix variation

The [first complete comparison of the revised bridge](oracle/failures/comparison-before-retry.json)
exited 1. The stock binary passed all ten mechanism matrix tests. The
linked binary reported two extra BadColor findings in native-range and
native-checkbox paired with design-mode. It accepted 2,692 cases. This
was the only changed target among 87 web binaries. The [original output](oracle/failures/matrix-before-retry.txt)
is preserved. Both unmodified test binaries were then run with the same
two test threads and network denial, setting EXACT_MATRIX_OUTPUT to
separate scratch directories. Both [stock](oracle/failures/stock-matrix-retry.txt)
and [linked](oracle/failures/linked-matrix-retry.txt) passed all ten tests.
Their 2,701 case records were identical, including diagnostics. Both
accepted 2,694 cases and published 6,486 documents. The same binary can
produce different results. These retries do not establish the cause or
erase the original failure. The comparison gate has no exception for
this target.

The second full comparison also failed that binary. It accepted 2,692
cases, with native-range and owned-delayed-state reporting BadColor
when paired with design-mode. To distinguish suite-level effects from
test capture settings, the original executables ran again in separate
processes with RUST_TEST_THREADS=2, captured output, no matrix output
directory and the same network denial. [Stock](oracle/failures/stock-matrix-capture.txt)
failed head+design-mode at 2,693 accepted. [Linked](oracle/failures/linked-matrix-capture.txt)
passed all ten tests. This establishes that the failure can appear
without pages K. It does not establish why the linked suite failed.
The diagnostic comes from style resolution outside the assigned source
files. The full-suite differences remain in evidence.json.

## Native route ownership on 3214567e

The unchanged whole check returned 0 with 1,033 passes, 51 failures
and 250 ignores on both web runs. The extra stock failure relative to
the preceding audit was every_mechanism_and_pair_publishes. Both dependent
runs had 85 passes, six failures and 21 ignores. We reused those stock
logs with the documented compare mode. The merge updated the route
owner’s codec and runner. The copies here are byte-identical.

The settlement pass sorts sources and then destinations. Grouping lets
all shells of one document share the latest applicable proof without a
record-by-shell product. The provider sees fresh requests in original
input order, including requests later overwritten. The Rust generator
runs the original settle_reasons with a fixture for candidate and prove.
It compares the request sequence and complete sorted map. A second
oracle compares the K bytes with the original four derived types, then
also checks the installed Value conversion and four-byte fragment path.
The generator uses the same inputs as the grammar run.

One initial mutation disabled a source loop and did not advance. We
stopped that run and discarded its outcomes. A progress check and a
same-source shell witness now cover it. Removing only the defensive
progress check is equivalent on well-formed and rejected inputs, as
explained in mutation-survivors.tsv. The first full fault build also
identified a missing private test helper. The fault builder now includes
the private helpers in both batches and checks all statuses as before.

### Native route comparison

Full comparison passed with 352 tests per arm, 64 targeted export faults, 64 substitution controls, 400 mutation outcomes and 1,062,500 generated batches. Stock web passed 1,033 and failed 51. Linked web passed 1,033 and failed 51. See the evidence at this commit for all individual results.
