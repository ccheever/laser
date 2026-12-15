# Apple images audit response

The independent audit of 74a884c05 found two accepted mutations and three
limits or scaling problems. It found no differing answer on the inputs it
ran. The Linux observations in that report apply to the earlier revision.
The [new evidence](evidence.json) identifies the local host and toolchain.

## F1. Stale generation

[The K replay](oracle/private.lsrk) now checks a missing engine generation,
both neighbours of 3, equality at 3 and u32::MAX, and the reported pair
with actual 5 and target 3. The production rule in admission.lsrk requires
a present generation equal to the target. The integrated probe compares
the real adapter with Rust Option equality on five inputs. It also flips
the completed reply for 5 against 3 and requires just that observation
to change. This isolates the predicate used after snapshot resolution.
The probe does not manufacture an engine and snapshot with divergent
private generations.

I applied m13 (`>=`) to a disposable copy. The first extended replay
failed test_aim_live_generation on all three arms, 89 of 90 passing.
The entry comparison also failed. The normal check repeats the source
mutation and requires the replay to fail.

## F2. Calls whose answers are ignored

[Entry observations](oracle/entries.txt) include the exact read result on
missing, empty, valid, incomplete and invalid text. The invalid field edit
also reads the captured session's error slot. The stock arm uses the
original read function. The generated comparison now runs the production
adapter on the same million input spans as the direct K call and repeats
the adapter comparison with forced windows.

[The test binding](oracle/call_trace.py) changes one operation's reply
after the generated status check. The operation still executes. For
aim_read, the probe requires a changed diagnostic length and bytes, a
valid input becoming a refusal, and the changed error in the field
session. The other controls exercise the generation predicate, modal
flags, source selection, native and field operations, export generation,
publication completion, acknowledgement, shown input, scrolling, size
admission and error reporting. [Integration](oracle/integration.py) checks
the observable change or a named failed test. It retains the independent
pre-call skips and per-test call trace. These controls sample real paths.
They cannot prove consumption of every output on every possible path.

The q1 copy returning Rust UTF-8 after the call failed on a missing
nonempty input. A second copy kept the missing-buffer result and returned
Rust UTF-8 for all present buffers. It matched ordinary observations and
failed the completed-reply control with `ignored K reply, aim_read`.
The mutation tables measure K replay and owner coverage separately from
these adapter controls.

## G1. Host lengths beyond u32

* [Wide exports](wide.lsrk) keep normalization, declaration recognition,
  hashing, duplicate precedence, diagnostic selection and output ranges
  in K. The host lends bounded windows, stores normalized bytes and name
  spans and appends the ranges K selects. The ordinary path switches to
  this protocol when its conservative output bound exceeds u32 or K
  cannot pack the result. The Rust oracle compares both paths on a million
  generated inputs, forced splits of long Unicode names and repeated
  declarations. [K replay](oracle/wide_cases.lsrk) includes short loans,
  split markers, a forced collision chain and cursors crossing 2^32.
* [Text admission](admission.lsrk) retries an incomplete final scalar of
  a nonfinal loan. It formats the absolute byte offset in u64. Forced
  widths of 4 through 16 exercise progress and error length. A null
  pointer with positive length still takes the missing-buffer path.
* Size admission checks the u64 end of each source before lending its
  bytes. The image batch validates all session windows before the single
  engine call. The updated size trace replaces the obsolete whole-buffer
  aim_span refusal with aim_size_range in both identity fixtures.
* The dialog adapter waits for the complete set of K modal flags before
  invoking any callback. The integrated probes compare zero, 65,535,
  65,536 and 65,537 records. A final invalid action delivers zero callbacks.
  A final wrong session leaves the applied size absent.

No multi-gigabyte physical buffers were allocated for these checks.
The wide paths have arithmetic and forced-split evidence. Memory
exhaustion remains possible. The queue and the dimension arena still
use u32 indices. Exhausting their backing storage can fail an assertion
in the mixed host. The partial rows retain these ownership limits.

## G2 and G3. Growth

[Storage](storage.lsrk) uses dense dimension rows and a half-full
open-addressed index. Insertion grows geometrically. Deletion moves the
last row and repairs the affected probe chain. Tests cover zero and
maximum keys, growth failure without losing old entries, deletion,
replacement and reuse. [The native owner comparison](oracle/owner.rs)
checks three passes over 40,000 descending keys against BTreeMap.

[Export generation](export.lsrk) uses one hash bucket per normalized
line with chained name spans. Full bytes decide equality after a bucket
hit. The large fixture compares 80,000 distinct exports and a late
duplicate with the original BTreeSet implementation. Both indices
have collision-dependent worst cases. The measurements in
[research.md](research.md) cover the audited input patterns.

## Coverage and reproduction

Run `./check.sh` for native, Wasm, Rust comparisons and integration.
Run `env -u RUST_TREE ./check.sh k` for the committed K inputs alone,
`./check.sh audit` for a new mutation run, and `./check.sh scale` and
`./check.sh bench` for timings. The generated reports go under
`$CARGO_TARGET_DIR/aim/results`. The driver checks the latest published
base snapshot and all other vendored sources byte for byte.

The [coverage table](coverage.csv) retains the three confirmed complete
files. The two mixed sources name the captured owner, engine payloads,
shared consumers and typed producer work that still run in Rust.
Native input-order and navigation fixtures still fail to compile without
reports. The two ignored scroll cases fail when explicitly enabled in
both implementations. The coordinator assigns independent review credit.

The [plan](oracle/mutation-plan.tsv) covers all eleven implementation
files. All 50 build, 185 ordinary export and 10 owner edits ran, plus
40 on each of eight other files. The driver rejected 563 of 565 with
no timeouts. The [two survivors](mutation-survivors.tsv) are redundant
writes in the queue and the map. These samples do not exhaust all edits.
