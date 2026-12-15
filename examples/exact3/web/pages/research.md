# Static web pages experiment

## What the checks establish

This is a partial port of three production files. [Evidence](evidence.json)
records both pins, the host and commands. Native64 and wasm32 each have
308 Lean-approved sites and 155 residual checks. The latter remain in
the executable. The checked release build still needs to validate the
borrowed slice bounds, especially in sorting and graph traversal.

| Input source | Count | What was compared |
|---|---:|---|
| Fragment mount ids | 397 | Original valid_root, fixture strings and boundaries |
| Script, label, path and link fragments | 96 | Pinned private leaves and independently assembled Rust expressions |
| Assigned test observations | 170 | Distinct inputs and answers from 4,663 logged calls, including 34 expression proofs |
| Cold URL admission | 60 | Six traces using the original KnownUrls::check and insert bodies |
| Generated id inputs | 1,000,000 | UTF-8 decoding plus valid_root against the native library |
| Generated URL grammar | 1,000,000 | Native comparisons on 941,176 strings and rejection of 58,824 ill-formed inputs |

The replay groups ids in sets of 20 and admissions by history. It runs
312 tests including 20 private tests on native-o3, ASan/UBSan with
forced checks, Pilot and Wasm. The two million generated cases use
optimized native bindings. Only the committed vectors and private tests
are run across all four arms. The grammar driver uses independent Rust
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
634 first successful returns across 40 distinct exports. The trace counts
each entry once per thread. See rung3.by_test for zero-based indexes
into observed.tsv. The four active pages.rs tests exercise other packages
directly, including 216 URL comparisons. Its ignored publication case
passed separately on both sides and reached 19 exports. All eight head
and native module tests passed. The root-static size failure is identical
on both sides, so that file gets differential credit only.

## Mutations and misses

Each export has one seeded source change in oracle/faults.py. A private
copy of that function is called from a copy of a passing test. Each case
changes only its selected call target. All 47 must fail under laser test.
A separate root fault changes the first-character rule. kmutate also
checks one seeded fault in each of the six implementation files against
the entire replay. This is a sample of the possible changes. The first
sweep missed replacing draws with true. A case with no proof, no draws
and no window, plus the window and draw priority cases, kills it now.

The linked harness has three negative controls. Returning a default
value before calling the path writer, expression proof or hook patcher
makes the selected Rust test fail. Bypass logs require the seeded marker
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
operations and records K diagnostic emission. Rust still serializes the
typed table into requests, potentially copying it per slug. Hash/set
replacement can also cost more. A new URL checks the entire committed
byte table and repeated admissions can be quadratic.

K owns the patch and head helper bytes, ancestor and arm dependency
walk, URL credit and the commit of the new offset and data. Rust
reserves storage, walks documents and nodes and still owns typed table
decoding and replacement. The script sanitizer and title quoting belong
to the resource writer. The static bridge retains plan iteration,
publication vectors, some error text, region selection and markup calls.

K computes the slot/action fixed point including mutation continuations
and timer effects. The expression walker has a root frame plus one per
slot and a cycle mark for each initializer. It checks resources, mutations,
ordered slot reads and URL reads in that order. Rust retains the
source map, opcode reader, snapshot and evaluator, sequencing of proof
phases, probe Scope and the published reason map. Packing every slot
initializer for each expression and testing all gates can do extra work
relative to short-circuiting in Rust. The bridge is substantial. The
missing sibling services are listed in [the blocker report](BLOCKERS.md).

## Benchmark and authoring

The [raw baseline](oracle/baseline.txt) measures 11 alternating pairs of
300,000 fragment id validations over the same 12 strings. Median elapsed
times were 1,654,625 ns in Rust and 803,708 ns through the K binding.
Every checksum was 175,000. Neither predicate allocates heap storage or
retains state. The combined benchmark process peaked at 2,113,536 bytes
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
