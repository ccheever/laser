# Static web pages experiment

## What the checks establish

This is a partial port of three production files. [Evidence](evidence.json)
records both pins, the host and commands. Native64 and wasm32 each have
443 Lean-approved sites and 183 residual checks. The latter remain in
the executable. The checked release build still needs to validate the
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
325 tests including 32 private tests and one width test on native-o3, ASan/UBSan with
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

The five assigned targets passed 29 cases, failed one and ignored one
on each side. All 26 cases from four files have reference observations
and successful K calls in their own test thread. The assigned run logged
738 first successful returns across 49 distinct exports. The trace counts
each entry once per thread. See rung3.by_test for zero-based indexes
into observed.tsv. The four active pages.rs tests exercise other packages
directly, including 216 URL comparisons. Its ignored publication case
passed separately on both sides and reached 21 exports. In another
scratch workspace the unchanged four active cases reached loc_call
6,671 times through the location owner’s K implementation. That check
uses native64 only. The four cases do not execute a pages export.
The individual location counts appear in rung3.location.by_case. All eight head
and native module tests passed. The root-static size failure is identical
on both sides, so that file gets differential credit only.

## Mutations and misses

Each export has one seeded source change in oracle/faults.py. A private
copy of that function is called from a copy of a passing test. Each case
changes only its selected call target. All 56 must fail under laser test.
A separate root fault changes the first-character rule. kmutate also
checks 30 seeded faults across all six implementation files against
the entire replay. This is a sample of the possible changes. The first
sweep missed replacing draws with true. A case with no proof, no draws
and no window, plus the window and draw priority cases, kills it now.

A wider sample initially survived at the sort-width exit and the timer
shape check. oracle/limits.py replays the actual loop initialization,
condition and update without materializing over 24 GiB of arrays. It
checks the last width for 3, 2^31 and 2^32−2 keys. The timer cases
vary the length of each input independently, including empty slices.
Another survivor changed the tag 2 row into a tag 0 row. The replay now
compares the explicit false head_path field byte for byte. A new vector also checks
malformed UTF-8 in a present host field.
Of the 30 sampled edits, 28 are refused. One equivalent edit allows an exact-length
prefix to reach the closing-brace test, where its final colon is rejected.
The other checks for a zero-length generated filename, which is impossible
because the prefix, decimal index and suffix total at least 11 bytes.
See mutation-survivors.tsv. The gate checks the file, line, source and
both sides of the edit. An unlisted survivor, timeout or missing result
fails the check.

The linked harness has five negative controls. Returning a default
value before calling the segment reader, path writer, expression proof or hook patcher
makes the selected Rust test fail. Returning an error instead of
calling loc_call fails the route-table case. Bypass logs require the seeded marker
as well as a failed assertion. These controls establish use of those
results only. Other dependencies and Rust code can still affect output.

## Ownership and cost

The base 006 copies provide scalar, text and UTF-8 checks, radix, digit
formatting and JSON quoting with their field and pull dependencies.
Local web_pages_table, span, compare and sort replace borrowed string
ordering and Rust sets with checked offsets and a stable merge. Equal
file names retain declaration order so that a collision commits the
same prefix. Continuity scans old URLs in order. The private path,
slash and matches helpers preserve root, query, empty segment and
parameter distinctions. web_pages_write and quoted fill checked drafts.

The route and location production files in vendor/route are unchanged.
The route join follows the upstream recipe with the base scalar reader.
The records join uses the sibling graph with duplicate base exports made
private in scratch. The bridge uses the route K path and canonical
operations and records K diagnostic emission. The plan semantics lookup
is copied unchanged under vendor/plan as a reference. The local reader
specializes the accepted wire language to one list of strings. It
returns spans directly into the argument bytes. A different tag,
truncation, invalid UTF-8 or trailing bytes yield an absent list.
The Rust adapter serializes exact_route::Table once per expansion.
K builds each request and checks the reply envelope, which still
copies table bytes per slug. A new URL checks the entire committed
byte table and repeated admissions can be quadratic.

K owns the patch and head helper bytes, ancestor and arm dependency
walk, URL credit and the commit of the new offset and data. Rust
reserves storage and still boots and walks nodes. K advances the
document queue, rejects stale serials, orders row drafts and matches
status keys. Rust decodes and edits the typed serde_json::Value table
and dispatches the high-level publication and diagnostic sequence.
The resource writer owns script sanitization and title quoting. The static bridge retains plan iteration,
publication vectors, some error text, region selection and markup calls.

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

## Benchmark and authoring

The [raw baseline](oracle/baseline.txt) measures 11 alternating pairs of
300,000 fragment id validations over the same 12 strings. Median elapsed
times were 1,901,209 ns in Rust and 894,500 ns through the K binding.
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

The Update 6 pin in the environment was used for both target builds.
The joined K check rejects duplicate declarations and the compiler
rejects unknown names. Both dynamic eq_at uses are length guarded.
The tests compare same-length mismatches, shorter slices, empty slices
and a same-size invalid route error prefix. The production files use no
f32 arithmetic, signed 64-bit slices, large fixed arrays or escaping arena loans.
WebSpan comes from the shared types import. The tagged navigation
request stays private to the group.

Selecting serde_json directly as a Cargo package enabled preserve_order
from unrelated workspace consumers and changed the request bytes.
Selecting exact-diag and exact-plan reproduces the web sorted-map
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

## Reference variation

The full stock mechanism matrix reported a BadColor diagnostic for
head+design-mode. Running the same stock binary with the one test
selected produced 2,694 accepted cases of 2,701 and passed. See
[the standalone log](oracle/stock-matrix-repeat.txt) and the original
[stock failure](oracle/failures/stock-web.txt). The full-run counts
retain the failure. The repeat does not identify the cause.
