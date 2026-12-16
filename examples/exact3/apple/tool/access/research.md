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
2,100,000 bytes and Rust 2,400,000. The first baseline's medians were
2.48 ms K and 2.65 ms Rust. The repeat control moved substantially, so
this does not establish parity. See baseline.json for raw samples.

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
