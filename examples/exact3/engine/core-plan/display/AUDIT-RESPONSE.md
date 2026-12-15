# Display audit response

The independent audit used revision aa1a78cb3. This response covers
display_scope.rs, style_selection.rs and tier2.rs on the pinned Exact3
reference. The group was updated from port/exact3 at f871cbfb9.

Run `./check.sh quick` from this directory for the adapter differential,
the named faults and the native and wasm32 replays. Run `./check.sh` for
those checks plus the per-file mutation sample, scope recapture,
unchanged Cargo tests and [evidence](evidence.json). Use the environment
and dependencies listed in [README.md](README.md).

## 1. Shared binding ranges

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

## 2. Missing parent and maximum button ID

Against the original implementation the new probe reported

    parent None button 4294967295 expected (false, 0) got (true, 1)

The second value counts literal callbacks. [The adapter](oracle/adapter/style_selection.rs)
now passes parent presence separately. [Both K checks](styles.lsrk)
require presence and equal IDs. The probe checks the result and callback
count for absent parents, unequal IDs and matching IDs including zero
and u32::MAX. Packet tests cover invalid presence values and truncated
requests. This changes the internal packet header for operations 40 and 57.

## 3. Layout depth

The [Rust comparison](oracle/grammar.rs) uses the real layout provider
to request paint-order gaps down chains of 127, 128 and 129 edges. It
requires zero, zero and one gap respectively and compares ordered keys
with Rust. [The K replay](oracle/private.py) supplies these three chains
directly as well. Changing 128 to 127 now fails the depth-128 packet.
The 256-frame guard retains its own boundary cases.

## 4. Skipped K calls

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

## 5. Duplicate claims

The merged lead change removed the three copied rows and uses a
separate inventory for sizes. Only [the group ledger](coverage.csv)
contains those paths. From the parent directory,
`python3 -B oracle/ledger.py --all` reconstructs the combined view.
No lead or sibling source was edited for this response.

## 6. Additional evidence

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

## Vendored sources

Both stale base copies were replaced with snapshot 006 before changing
the implementation. [Snapshot verification](oracle/snapshot.py) prints
all matching published snapshots and requires the newest. Isolated
archives check the same files against committed SHA-256 digests. A
local edit to the exported text file failed the build as expected.
The plan layout remains the upstream code layout.

## Post-fix mutation sample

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

## Results after the fixes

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
