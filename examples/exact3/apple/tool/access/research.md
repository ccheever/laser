# Access fixture study

## Workload fixed before measurement

Compare creation of an owned resident socket file name for every fixture
and PID in socket.jsonl. Use the original Rust format expression and the
release K writer with one caller-owned Vec. Both publish an owned UTF-8
string, check all bytes before timing and drop the result on every call.
Exclude temporary directory lookup and filesystem actions. Use nine pairs
of 2,000 passes in alternating order, measured in nanoseconds with the
Rust global allocator counting requested bytes and allocation calls. Include
a repeated Rust control. This shared-host baseline cannot qualify a release.

## Socket results

The first run matched 30 names on three native arms and Wasm. A separate
test refused malformed UTF-8. Base 007 supplies validation and decimal
formatting. For 60,000 names each arm made 60,000 allocations. K requested
2,100,000 bytes and Rust 2,400,000. The first run's medians were 2.48 ms K and
2.65 ms Rust. The audit run took 3.870 ms for K, 3.675 ms for Rust
and 3.719 ms for the repeat Rust control. The comparison
changed direction and does not establish parity. The raw pairs are in
initial-baseline.json and baseline.json.

## Plans and observations

The differential joins the lead's controls, diagnostics, selection, haptics,
devices and admission code in writer order. Diagnostics provides the full
number and JSON modules before the smaller projections. Without it the
first join failed with unknown base_integer and base_quote. The oracle
calls original Rust admission and selection on the compiled fixture plans,
including generated duplicate variants and all 19 status products. Provider
logs are recorded completions. The actual 37 verdicts include two refusals,
one for the unpresented region role and one for the malformed manifest.
The latter is injected after compilation so it reaches the admission call.
The 37 cases passed on all three arms and Wasm. No inference about product
construction follows from plan admission.

The copied scene reader and a local counted ancestor walk borrow a row
projection of the three gate controls and eight engine snapshots. The
observed work was 193, 249 and 4,225 reads. The 64-deep ancestor walk
exceeds the test budget as required. This is a negative control. The K
walk searches a row slice by ID, so the count measures logical reads,
not its memory accesses. The engine, scene application, navigation coverage,
input delivery and reading order remain with the reference.

The status replay compares ordered failure categories and numeric operands
including before and after scope violations. Rust retains the full private
diagnostic strings and rendering. Visits queries use the first report and
last valid value per key. Inputs derived from nine probe assertion lists
are synthetic fixtures, not simulator output. The real Dialogs.swift
mutation is compared byte for byte. A first replay trapped on 28 short
prefixes. Explicit length checks fixed it without changing any vector.

## Simulator boundary

The tree probe constructs an empty Simulator inside the test build. It
owns no device. It runs the real tree_in on the four checkpoint filenames
in the tests with three synthetic valid documents and a malformed one.
The oracle checks the publication bytes or their absence. K requests a
read, directory creation and a write of the original loan in that order,
or returns the parse failure. All 16 vectors passed including the precise
error. The probe does not measure UIKit, XCTest or a CLI session.

## Evidence and limitations

The fixed corpus contains 267 observations and 13 private tests. The
status reader now takes the Rust arithmetic mode explicitly. A wrapped
sum below an operand identifies overflow in the row or running total.
Checked execution refuses with code 7 before publishing anything.
The limit oracle runs the same 30 inputs with overflow checks on and
debug assertions off, then the reverse. It compares both panic and
success outcomes, including an earlier scope error suppressing overflow
and a later invalid field losing to an earlier panic. Of the checked
inputs, 14 panic. The other mode wraps. The generated Rust binding
checks slice lengths before narrowing. Inputs larger than a u32 window
are outside this test adapter's interface.

The generator uses seed 1267183. It compares the optimized K ABI with
Rust on one million constructed inputs apiece for visits, posts, work,
socket names and Swift seeds. The inputs vary separators, repeated and
missing keys, signs, count bounds, Unicode, NUL, inserted and deleted
rows, wrong phases and partial or multiple anchors. For valid Swift
input the original Rust helper supplies the bytes. Where the anchor
count differs from one, the generator checks the helper's assertion
condition and samples the original panic. Separate invalid UTF-8 probes
use std::str::from_utf8 at the string boundary. The fixture helpers
themselves accept only valid Rust text.

K scans the first matching diagnostic for each requested key. Repeated
queries trade storage for scanning. It does not expose map iteration.
The cursor now advances in a counted loop with one step per input byte
and the trim loop uses the byte count as an upper bound. This permits
an unterminated last line without ever advancing past u32::MAX.

The first audit sweep showed that removing the marker-order check went
undetected with only deletions and extra markers. Keeping nine phases
and swapping or misspelling one caught it. A diagnostic lacking an
equals sign and an empty first report before a valid second one exposed
additional blind spots. Two corrupt cursors led to nonterminating Wasm
trials in the exploratory sweep. Those trials were stopped and discarded.
Running the offset-zero anchor first and bounding the visit walk let the
revised sweeps finish. No interrupted trial is counted. The final sweeps
refused 187 of 195 changes. See mutation-survivors.tsv for eight
equivalences. Each cache key covers the compiler, file, emitted cases,
runner and all joined vendor code. The Wasm stage runs first and only
survivors run the native, sanitizer and Pilot stages.

Each generated local ABI entry gets an independent bypass build. It
returns a recorded result that passes the comparison while losing the
required call. For the counted scene the compared result is the sum
over the entire fixture. The separate provider probes use the
action-duplicates Contract and the original fake-xcrun panic test. They
exercise six routes in the shared archive. The two lifecycle bypasses
replay job words captured in the control. These additional checks leave
the original assertions intact. No claim extends to unexercised symbols
in other writers' adapters.

## Additional controls

The separate faults command changes one input predicate or decision
in the joined K at a time. Flipping the binding-kind guard broke the
product screen. Asking for the next property ID broke apple-images.
Admitting every nonempty plan lost the container refusal. Changing
the primary checkpoint selector broke the first accessibility document.
Treating a failed JSON parse as success lost the fourth document's
error. All five mutants built and failed by returning a wrong result.
The lead's source files stayed unchanged.

## Host results

Both runs of the original targets produced the same failure names.
The alert Swift matrix and the framework test need the iPhone simulator
SDK, the three world checks need Metal, and the tool source ratchet
reports a 66-line excess. The exact-macos dependent passed all enabled
tests. Actual host counts and commands are in evidence.json. The outside
reader, CLI, simulator and release link paths remain unmeasured. The
source checks alone cannot replace these paths. No production Rust was
removed. No compiler change or independent review is claimed.
