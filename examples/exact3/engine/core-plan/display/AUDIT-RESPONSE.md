# Display audit response

## Final review at 513a16a27

The reviewer confirmed all three source rows at rung 2. G1 through G3
identified missing checks. The new tests exercise the same production
K and adapters. Run `./check.sh quick` for the comparisons, controls
and packet replays. The full `./check.sh` also recaptures the scope
trace, runs the per-file mutation sample and tests the integrated
adapter. See [README.md](README.md#checks) for the environment.

### G1. Repeated display declarations

Before adding the vectors, Y4 passed all 1,356 packets. The mutation
lets the last display declaration decide whether the box is inline.
The [new Rust probe](oracle/audit.rs) supplies all eight generic stacks,
a Text node, two display declarations and padding_top. Plan::validate
accepts all four combinations of inline and block.

| First display | Second display | Promoted rows | Needs tier 2 |
|---|---|---:|---|
| inline | block | 1 | true |
| block | inline | 1 | true |
| block | block | 0 | false |
| inline | inline | 1 | true |

For every promoted row, both implementations report node 0, padding_top
and the reason `non-atomic inline box edges`. The probe records the
original Rust answers to both queries in the [vectors](oracle/vectors.tsv).
Y4 now fails packet 691 on the inline followed by block case.

### G2. Adapters that discard K replies

I reproduced SKIPA by calling operation 32 and discarding its result,
then folding the Rust unread_row table. The previous quick check exited
0. The same substitution in a new clean export exits 1 with

    RuntimeError: ./audit reply unread_rows: adapter result unchanged after altering K reply

The [builder](oracle/adapter_probe.py) now instruments the generated
binding after its success check. Each of the 40 [entry probes](oracle/entries.rs)
runs in three fresh processes. First it compares the actual K result with
Rust and checks the operation ran. Next it bypasses the adapter. Finally
it changes one successful K reply while leaving the adapter intact.

For unread_rows the last process toggles mask bit 512. Other controls
change a predicate, an index, a word in a returned slice or a character
in a string. They preserve valid result shapes. The probe requires the
injection to execute and the comparison to fail. An abort or a failed
build cannot satisfy it. A discarded K result would leave the comparison
passing, so the runner rejects that adapter. The two earlier dispatcher
controls remain in place.

### G3. Equal-depth fill paths with different step counts

Y2 also passed all 1,356 old packets. The [new guard comparison](oracle/audit.rs)
follows parent edges to arm A. Its callers are B and D. B has callers C
and D, and D has caller E. The walk reaches D twice at the same frame
depth but with different numbers of steps already spent. Coalescing
these visits by depth alone can discard the longer path.

| Parent edges | Longest path in arm visits | Rust and K permit the read |
|---:|---:|---|
| 253 | 257 | yes |
| 254 | 258 | no |
| 255 | 259 | no |

At 254 parent edges, A–B–C and A–D–E fit. Only A–B–D–E crosses the
limit. Removing the step count from the key loses that path and changes
the answer. Y2 now fails packet 705. The three expected results come
from the original private guard_payload function. This is a direct guard
fixture with a supplied fill table, independent of plan admission.

### Reproducibility

The [new named mutations](oracle/audit_faults.py) include all seven X
changes and Y2, Y4, Y9 and Y10. Together with the previous 20 faults
they run on top of the unmodified packet baseline. Eleven new Rust
answers extend the previous 671 without changing them. Both standalone
replays passed 1,367 packets in a fresh archive with no Rust source
tree. The launch environment selected Update 5 and its Lean checker.
The latest published base snapshot remains 006. Recopying both listed
files left their bytes unchanged.

The earlier sections below record the test counts at their respective
revisions. [REPORT.md](REPORT.md) and [evidence.json](evidence.json)
give the current run.

## Second audit at 3b5476346

Run `./check.sh quick` for the Rust comparisons, bypass controls, native
and wasm32 replays and all 20 named mutations. The full `./check.sh`
also samples every implementation with kmutate, recaptures the scope
trace and runs unchanged Cargo tests. See the [environment](README.md#checks)
and [evidence](evidence.json).

### F1. Adapter entries that could skip K

The test previously covered the two named scope and style entries from
the first audit. The [builder](oracle/adapter_probe.py) now discovers all
public and parent-visible functions in the three replacement modules and
includes the two methods published through OFFSET_BASES. It instruments
a scratch copy of the generated binding. Each of the 40 entries runs in
its own process with a [Rust comparison](oracle/entries.rs). A matching
return value alone cannot pass. The expected K operation must run.

Each comparison runs again with a bypass injected at that entry. The
iterator entry skips the operation producing its rows so it keeps its
opaque Rust type. The other entries return a default value immediately.
A bypass must execute and the comparison must fail. Two additional
checks replace the carried-style call and the general query dispatcher.

In particular, measures_typography runs separately from typography_style
even though both use operation 33. The plan includes text wrap style.
The guard_payload check compares LoadItem and LoadBound in an Each region
at depths 0, 1 and usize::MAX. It requires fresh calls to both 13 and 14,
without and with a fill table.

As a separate check, the reviewer's edits were applied to two exported
copies of the production adapters. The quick check with SKIP2 exited 1
at `./audit entry guard_payload`. The quick check with SKIP3, changing
only measures_typography, exited 1 at `./audit entry measures_typography`.

### F2. Reusing one scope across component modes

The [mixed regression](oracle/audit.rs) came first in 060b38388.
With the original adapter it failed in both directions.

    first false mode true expected true got false
    first true mode false expected false got true

The plan has one When arm, a component definition and a literal block
binding. The [adapter](oracle/adapter/display_scope.rs) keys the cache by
component mode. On a change it rebuilds both the caller table and the
readiness workspace, then uses operation 10. A repeat in the same mode
uses operation 11. K still decides visibility. Both orders, same-mode
repeats and switches back now agree with the unmodified reference.

### F3 through F6. Packet evidence

The six changes below all passed the old 1,333-packet replay locally.
The [new cases](oracle/private.py) distinguish each at the indicated
zero-based packet index. Both quick and full commands test the
[mutations](oracle/audit_faults.py) after the baseline passes.

| Finding | Mutation | Packet | Observation |
|---|---|---:|---|
| F3 | A9 | 472 | A fill arm that is also a component definition forbids the jump. The otherwise identical ordinary fill permits it. |
| F4 | A7 | 465 | Slot index equal to count is unavailable. The next words resemble a readable slot. Empty and one-slot tables exercise both limits. |
| F5 | A10 | 473 | A caller-only derive passed to a prop makes the prop late. The settled reader becomes unavailable. The test checks the final result and readiness words 2, 1, 4. |
| F6 | A3 | 459 | A relative child with parent state 3 must refuse. States 0, 1, 2 and u32::MAX are covered too. |
| F6 | A6 | 463 | Multiplying the first overflowing arm count by five traps. The real division guard refuses the packet without a trap. |
| F6 | A11 | 478 | A non-auto text wrap style also promotes a TextInput. |

The slot-index test is a malformed packet check. It makes no claim
about a successful Rust answer on an invalid plan. The prop cases
also exercise a captured caller and a cached query. All twelve A-series
changes and the eight first-round changes fail a native packet. The
guards now have behavioral checks independent of the Lean floor.

### F7. Integration failures

[The integration gate](oracle/integration.py) compares the observer
and adapter plan totals, names of failures, diagnostics, generated
census digests, scope trace and dependent results. A matching stock
census failure still exits 1. An additional failure, missing suite,
different trace or changed ledger exits 2 with details. Passing all
suites is required for exit 0. [Fourteen control cases](oracle/integration_test.py)
include the two extra failures seen with SKIP2, both with and without
a failing stock census. These are checks of the gate itself. Cargo
results are recorded separately.

On compiler 9d7587d8 the full run exited 1 with only the stock census
failure. The adapter passed 457 plan tests and 177 dependent tests,
with two ignored. Both 1,356-packet replays passed. The 503-change
sample had the same 499 refusals and four documented survivors. See
[the report](REPORT.md) for scope and benchmark limits.

## First audit at aa1a78cb3

The sections below describe the original reproductions and first-round
measurements. The second audit above supersedes their counts.

### 1. Shared binding ranges

[The regression](oracle/audit.rs) creates all eight generic stacks, one
written style binding with ID 204 and two text nodes referencing the
same range. It requires Plan::validate to succeed. The original Rust
returns two promotions. Before the fix the adapter aborted with exit
134 and `assertion failed: len <= n`. The old capacity counted backing
rows. [The adapter](oracle/adapter/tier2.rs) now bounds the output by
the projected input words. Every binding visit accounts for four words
and emits at most three. The comparison covers both orders of skipping
one node, skipping neither and skipping both. The K replay also checks
exact and short output loans.

### 2. Missing parent and maximum button ID

Against the original implementation the new probe reported

    parent None button 4294967295 expected (false, 0) got (true, 1)

The second value counts literal callbacks. [The adapter](oracle/adapter/style_selection.rs)
now passes parent presence separately. [Both K checks](styles.lsrk)
require presence and equal IDs. The probe checks the result and callback
count for absent parents, unequal IDs and matching IDs including zero
and u32::MAX. Packet tests cover invalid presence values and truncated
requests. This changes the internal packet header for operations 40 and 57.

### 3. Layout depth

The [Rust comparison](oracle/grammar.rs) uses the real layout provider
to request paint-order gaps down chains of 127, 128 and 129 edges. It
requires zero, zero and one gap respectively and compares ordered keys
with Rust. [The K replay](oracle/private.py) supplies these three chains
directly as well. Changing 128 to 127 now fails the depth-128 packet.
The 256-frame guard retains its own boundary cases.

### 4. Skipped K calls

[The harness](oracle/adapter_probe.py) compiles the production adapters
and reference modules together in a scratch copy. It uses Cargo's
reported libraries and generated admission tables. A counter in a copy
of the generated bindings records which K calls the adapters reach.
Each probe runs in a separate process. A Rust answer returned without
calling K fails the call requirement even if its value is correct.

* The scope probe calls both COMPONENTS modes with cold and reused
  inputs. It switches between an available literal and an unavailable
  parameter read in both orders. Operations 10 and 11 must both run.
  The full check independently collects the crate's real call trace.
* The style probe accumulates the unread mask and requires operation 32.
  Replacing both adapter bodies as in the audit made a clean archive's
  quick check exit 1 at `./audit unread`. Restoring unread_rows while
  leaving the scope bypass failed at `./audit scope`.
* Both early returns now run as negative controls in every quick and
  full check. The carried-style and shared dispatcher bypasses remain.

### 5. Duplicate claims

The merged lead change removed the three copied rows and uses a
separate inventory for sizes. Only [the group ledger](coverage.csv)
contains those paths. From the parent directory,
`python3 -B oracle/ledger.py --all` reconstructs the combined view.
No lead or sibling source was edited for this response.

### 6. Additional evidence

[The generator](oracle/grammar.rs) uses seed 0x1258. Every iteration
checks all eight paths, including both count operations. One million
iterations cover selection (23), counts (35 and 36), ordinal formatting
(39), binding names (59), grid lookup (43), offsets (51), panel flow
(46) and positioned gaps (56). It exercises exact tokens, near misses,
Unicode spaces, controls, embedded newlines, long words and nested
expressions. The panel projection supplies a proven local guard and
compares flow eligibility with Rust's private flow_box. Malformed UTF-8
cannot enter Rust as a string. Extra packets compare Rust UTF-8 rejection
with the K refusal code. Grid lookup uses the same code for absence.

The first generator fixture used a literal height and never proved
a parent. A closed slot now exercises accepted and rejected offsets.
The run accepted 638,814 offsets and counted 6,919 viewport exemptions.
These checks supplement the separate million-plan promotion comparison
and million UTF-8 byte sequences.

[The checked append guard](common.lsrk) is shared with the packet
harness so it can be tested up to u32::MAX without allocating 4 GiB.
M6 changes that guard to unchecked addition. The new cases reject it.
The release check also rejects a drop below 719 Lean approvals.
[All eight audit changes](oracle/audit_faults.py) must compile and
fail a packet. A failed build alone does not qualify.

The unchanged Rust census remains a [rung 3 blocker](BLOCKERS.md).
Both the observer and the adapter use fresh Cargo target directories.
The reference tests and expected ledger are left untouched.

### Vendored sources

Both stale base copies were replaced with snapshot 006 before changing
the implementation. [Snapshot verification](oracle/snapshot.py) prints
all matching published snapshots and requires the newest. Isolated
archives check the same files against committed SHA-256 digests. A
local edit to the exported text file failed the build as expected.
The plan layout remains the upstream code layout.

### Post-fix mutation sample

The full seed-1 run tested 503 faults across all 13 implementation
files. It refused 499 with no timeouts. The [remaining four](mutation-survivors.tsv)
change an unused letter-case flag in decimal output, remove an explicit
sentinel return with the same cast result, repeat an existing length
guard, or repeat an unchanged pass within the readiness bound.
The readiness mutation can add work on a cycle. It does not change the
published state. The sample changed when the guard moved and the
caption header gained a word. A preflight exposed two more untested
conditions. The replay now rejects an overlong percent request and
checks the inclusive catalogue and string-span bounds. All 40 style
mutations failed in the final sample.

### Results after the fixes

A clean archive passed `./check.sh quick`. The native and wasm32
standalone replays each passed 1,333 of 1,333 packets without a Rust
source tree. The depth mutation M4 failed packet 436 with status 0.
The arithmetic mutation M6 failed packet 438 with status 2.
All three assigned paths occur once in the aggregate coverage ledger
at 2cd2451f3. Each now reports complete at rung 2.

The full check exited 1 with `Integration did not pass. See rung 3.`
The 535 observed calls yielded the same 206 distinct traces. The
adapter run passed 634 tests with two ignored. Its sole failure was
the same census assertion as stock Rust. The three generated ledgers
matched byte for byte. See [REPORT.md](REPORT.md) and
[evidence.json](evidence.json) for the counts and compiler pin.
