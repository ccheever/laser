# Apple tool measurement

The 19 assigned files account for 3,798 Rust lines. All three production
rows still depend on Rust. There is no complete row or rung 3 claim.
No shipping code, Rust oracle, shared types or compiler files changed.

| Highest rung | Files | Rust lines | Evidence |
|---|---:|---:|---|
| 3 or 4 | 0 | 0 | Full replacement still blocked |
| 2 | 3 | 1,012 | Partial launch, ratchets and product recording |
| 1 | 7 | 1,848 | Original test inputs replayed |
| 0 | 9 | 938 | Missing real device, host and snapshot inputs |

These lengths describe the original files, including each partial
file's untranslated work. See coverage.csv for the individual rows.

## What changed on Update 7

* launch.rs now imports AtLaunch and AtMark for a 22-row reading.
  K validates the entire series, selects commands, retains phone
  stream state and renders the 15 report lines.
* ratchets.rs now checks a batch of products in K. A sorted arena
  supports name lookup. K emits the size failures and advice.
* recording.rs now renders and edits the row, validates the revised
  limits, checks the measured product and decides whether to write.
  The host lends two u32 parser tapes and performs the IO.
* tests/launch.rs rose from untouched to replayed. Five command cases
  exercise the linked tool. The sixth feeds the original Swift test
  double's ten inputs through K for all ten rule variants. Swift
  remains the oracle. This test helper does not replace UIKit.

## Verification

Run ./check.sh in the sourced lane. The compiler reported
3214567e49a7c269f30b969994aa3e2fde1541a2 even though the header in
COMPILER.md still named dc92ac9b. rustc reported 1.100.1. The initial
rerun passed 409 cases per arm and six additional probe checks.
The final library build approved 2,063 of 3,271 sites with Lean and
retained 1,208 checks. The lead join built 515 sources in 15 groups
with 17,255 approvals and 9,765 residual checks. The repository check
passed all 22 budget cases, issue formatting and 2,477 references.

The final run passed 399 fixed vectors plus 45 private checks on each
of the three native arms and Wasm. A separate native library passed
four original symbol cases and two guard cases. The presentation suite
passed 100 Swift comparisons and one guard test per arm.

The check ran one million iterations for each group in evidence.json.
The launch loop checks identifiers, bundles, commands, console marks,
stream state and series. Full readings and display text are sampled
every 128th iteration. Six groups cover assessment, limits, settings,
interim detection, source scope and line counting. Two more cover
edits and revisions. The catalogue generator checks scan, formatter
and input roots. The tests compare successful bytes, result tags and
selected error text. They do not establish exact malformed TOML
diagnostics, full grammar coverage or multi-window inputs.

The 234 float edge cases include both zero signs, infinities, NaN and
subnormals. Numeric results use bit comparisons with NaNs compared by
class where Rust JSON would erase them. The round probe matched 48
inputs in each of two opposite overflow and debug assertion modes.

All 33 original-body substitutions lost their required K witness.
The four installed modules have reviewed digests. Both fixture samples
refused 12/12 changes. Production refused 163 of 168. Five equivalents
are explained in mutation-survivors.tsv. Unchanged samples retain
their original pin and input hashes. See research.md for intermediate
failures and the limits of this evidence.

The schedule benchmark alternates Rust and K over 100,000 complete
schedules. Median time across seven pairs was 2,360,250 ns for Rust
and 3,353,250 ns for K. K was slower in all seven. Peak process RSS
was 1,720,320 bytes for both. This measures schedule construction
including ABI calls. See bench.json for raw samples.

## Integration and blockers

The final linked run matched the control. The commands and full failure
sections are in integration.json. The host and product requirements
prevent an all-green run.

| Suite | Passed | Failed | Ignored | Filtered |
|---|---:|---:|---:|---:|
| exact-apple-tool library | 419 | 5 | 43 | 1 |
| launch | 6 | 0 | 0 | 0 |
| ratchets | 8 | 0 | 6 | 0 |
| exact-macos dependent | 128 | 0 | 77 | 0 |
| Each variant | 561 | 5 | 126 | 1 |

The library includes 22 measure cases. Twenty-one pass. The proxy
case reports “Swift has 23066 lines, ceiling 23000; reduce its source”.
The simulator framework case reports “SDK \"iphonesimulator\" cannot be
located”. Three generated world cases fail during the Metal build
with “unable to find utility \"metal\", not a developer tool or in PATH”.
The omitted termination test attempts to signal PID 1 outside this job.
The other integration binaries of this large crate were outside this
paired run. Passing a dependent suite does not establish that every
test reaches a replaced body.

The nine rows at zero depend on three kinds of inputs.

* Five ignored tests in ratchets and one in requests require real
  product builds and prepared archives. The two active requests tests
  reach the K symbols parser. The ignored cases remain ignored.
* check_main runs nm on optimized session and development archives and
  prepared host binaries. The host, core, generic_core, generic_used
  and used programs require a selected CoreEngine::product session
  through take_revision. No complete K session is exposed here.
* images needs the live captured session, applied snapshot and borrowed
  image source. The image entry port still depends on Rust for this.

The launch callback remains open and capturing. Rust also retains
public JSON conversion, pipe and child lifetime, path traversal,
clocks, bundle attribution, live product projection, some diagnostics
and ledger file IO. The host lends u32 event windows to TOML. Exact
allocation failures, checked overflow in the full rendering path,
inputs larger than a binding window and cancellation during a live
child remain unproved. The compiler examples under repro reproduce
three rejected forms. The three host fixture examples compile and
illustrate missing data. The lane BLOCKERS.md lists each path and
line count with its dependency.

The full command reuses a paired comparison only when the production
source, shared types, adapter, Rust files and toolchain match its key.
The last test-only change reused the fresh recording comparison.
A preceding pair raced an overlapping scratch copy and failed two
navigation tests when sender.png could not be opened. It was excluded.
Fresh isolated runs matched. The driver now locks each complete pair.

## Earlier failures

The initial offline control lacked ibex-bc. The game workspace lacked
dispatch2. One locked fetch per missing workspace restored those inputs.
The unmodified ratchet filter then passed six and failed the proxy
case above. The first broad control passed 418 and failed six with
“package collision in the lockfile” for exact-canvas from two trees.
Separating the Cargo target fixed that collision. An Xcode-selected
probe failed with exit 69, “You have not agreed to the Xcode license
agreements.” The default tools remained selected.

The first direct TOML import failed “base_toml failed certify no_alloc,
base_toml_sorted failed certify no_alloc”. A scratch join worked.
An early Wasm fixture failed “stack frame size (100656) exceeds limit
(65536)”. The fixed fixture now borrows 128 event rows and keeps its
entire input. The first six symbol helper checks reported BoundsTrap
and passed after checking remaining width. Early mutation runs exposed
truncated JSON and CR-only suffixes. Two looping mutant children were
stopped individually. The final driver bounds each mutant Node process
to five seconds. See research.md and the lane BLOCKERS.md for details.
