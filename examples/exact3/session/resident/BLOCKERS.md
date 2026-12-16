# Resident blockers

## File limits on compiler 3214567e

The following limits concern production ownership and full test replay.
The pinned Rust tree remains unchanged. The standalone reductions
use a temporary directory under CARGO_TARGET_DIR. The history,
selection and pending request checks now pass in the joined build.

### session/src/state.rs (1,492 lines)

The lead's shared EngineRegistry now covers repeatable factory
requests, lifetimes, comparison loans, atomic publication and Post
verdict consumption. Reopen and Input use it in the live adapter.
A failed creation spends a serial. A rejected candidate or a replaced
live engine remains reserved until Rust drops the typed resource and
K accepts its receipt. No resident copy of the shared type is needed.

EngineRegistry describes a host slot. It cannot construct an E from
the captured application or a mutable CompileSession, execute a typed
engine method, produce the original String diagnostic, or release
the live factory on State destruction. The Rust bridge still holds
the repeatable closure and typed engine values. The private direct
replay test asks for an independent E and never installs that engine
into State. It shares the host replay code. NOTES.md lists the required
provider and payload operations.

The stored function reduction remains historical context. The
command `python3 -B repro/run.py factory` reported exit 2 and
`K line 4: expected one typed field per line`. A registry avoids the
need to put a captured closure in a K record.

### Combined build at integration 9103dc16d5

`./check.sh joined` attempts all 16 groups. The unchanged lead build
stops with `AssertionError: vendor/contract/syntax/members/test_steps.lsrk`
because the published Contract file has changed. In an isolated
copy, refreshing that input exposed
`AssertionError: vendor/forma/edit/packet.lsrk`. The current Forma
declarations also call helpers in edit/wide.lsrk.

Further scratch trials hit `shared type SesHostOffer conflicts` in
hosting and host_edits, then a duplicate CliRange. Qualifying the
two hosting names and merging identical private closures exposed
incompatible calls. The hosting caller passes SesAcceptedEdit and
index to ses_host_argument while host_edits takes SesHostVisit and
point. Origin passes six arguments to the two-argument ses_under_root.
These changes require the affected owners. No other checkout files
were changed.

`./check.sh joined resident` keeps the previous 11 resident integration
groups in the lead's order. It stages published Contract and Forma
inputs under the build target and includes the private wide diagnostic
helpers. joined.json identifies the exact scope and provider hashes.
It exercises the lead's registry test along with the resident tests.
The excluded groups in this focused run are host_edits, hosting,
origin, driver and inspect.

### session/tests/fixtures.rs (446 lines)

The immediate blocker is an authoritative matching diagnostic for
verify.incomplete. The pinned CLI and record.json disagree on the
actual field. Running `python3 -B repro/run.py fixture` compares the
differing suffixes and exits 1 with `0/1 passed` on all three arms.
The reduction preserves both strings from the stock output in
evidence.json. An upstream decision on the expected advice is needed
before exact replay can pass. The ignored web case is documented
separately below.

At session/tests/fixtures.rs line 151 the actual text adds “Or
declare a bounded list type on the state slot, for example
`state items: Item[256] = ...`.” The expected text ends after the
slice example. The web case requires the missing Chromium carrier.
Changing the fixture or installing a browser would change the control.

## Integrated behavior still in Rust

The resident graph includes waits, history and selection.
The following checks replace earlier reductions that stopped at
missing provider functions. Each can also be run individually with
`python3 -B repro/run.py` and the argument shown.

- `history` exercises the arrival field from state_tests.rs (1,436
  lines). It commits a turn, uses ses_record to select the journal
  rank across a reset and verifies the original arrival. The Rust
  engine still constructs turns and typed entries and compares them
  during rebuild. Rust owns the private test hooks.
- `selection` exercises equal-movement prefix candidates for
  state_tests/audit_regressions.rs (250 lines). It checks inclusion
  and checkpoint identity through the selection provider. Typed
  edits, source rebinding and Studio board changes still need
  epoch-scoped payload loans from the engine and editor.
- `notes` covers the pending Post boundary in notes_slice.rs (74
  lines). The request excludes Run until completion. K consumes the
  borrowed verdict handle before deciding to run a queued input.
  Rust runs the Unix socket, reordering proxy and CoreEngine.

These are focused checks. The separate case_hits in evidence.json
record exactly which calls the original test bodies made in each
isolated process. A trace does not show that K owns the entire actor.

The Rust children of state.rs access the same private state.
state/replies.rs removes a ticket directly from books.outstanding.
state/style.rs reads the between prefix and appends source shifts
after a call. record.rs reads held work, journal and revision history.
The adapter routes ticket operations to the persistent K index at
the field declarations. It retains E::Capability, Seen and Reply in
Rust slots. Stable integer handles alone cannot regenerate the
canonical Debug bytes or compare engine results against a prior turn.
Rust still constructs the candidate, runs the replay driver and
executes file and engine effects. See NOTES.md for the requested
ownership and lifetime interfaces.

The initial unlinked state:: run returned 52 passed, 2 failed. The
compiled_argument_tests.rs failures were “the first badge must be
selectable” at 600 and “Absent { reason: Ambiguous }” at 489. The
unfiltered failures and the dependent result are recorded in evidence.json.

## Friction

All three reduced programs below were run with compiler 3214567e.

### Successor proof

MountKey::new uses a checked successor for a present use id. Running
`laser verify successor.lsrk --lean` on this reduction leaves the
overflow check in place.

```
pub fn successor(id: u32) -> u32:
	if id==4294967295: return 0
	return id+1
```

```
[LEAN_CERT_MISSING] successor (line 3:2 (64..75)) site #0 [arith_overflow]: cannot prove `id <= 4294967294` from cutpoint facts: id >= 0
```

I kept the guard and the runtime check. I would like a branch that
excludes the maximum to establish the successor bound.

### Row prefixes

For the ordered scene differences in delta I wanted to lend just
the initialized prefix of each mount buffer. Running `laser check prefix.lsrk`
on this reduction gives the diagnostic below.

```
pub record Cell:
	ticket: u64
pub fn caller() -> u32:
	var rows: FixedArray[Cell,4]=fixed_new()
	return rows.as_slice().take(0).len
```

```
[LSR0107] Error line 5:2 (97..131): unknown method `take` for this receiver
```

I passed the full row loans and checked their live lengths explicitly.
A row version of the scalar slice prefix operation would simplify this.

### Read-only search inside a writer

Books::take looks up a ticket before changing a row. Running
`laser check read.lsrk` produces the following result.

```
pub record Cell:
	ticket: u64
fn find(rows: Slice[Cell]) -> u32:
	return rows.len
pub fn caller(edit rows: Slice[Cell]) -> u32:
	return find(rows:)
```

```
[LSR0105] Error line 6:2 (129..147): argument `rows` of `find`: expected `SlabView[Cell]`, found `Slice[Cell]`
```

I passed the edit loan into the binary search as well. A read-only
reborrow for the duration of the search would express its actual use.

### Short prefix probes

For style_trace, `target.eq_at(0,b"node ")` on `b"0"` returned
`Err(BoundsTrap)` through the native binding. I wrote
`target.len>=5 and target.eq_at(0,b"node ")`. A starts-with operation
that returns false on a shorter haystack would express this directly.

### Persistent ownership

The original sorted prefix moved rows while preserving each slot.
The replacement trie pairs independently reusable branch and leaf
space. Erasing a branch must preserve the ticket at its arena offset.
The free list carries the released one-based payload slot separately.
Returning rank would drop the wrong capability. A checked loan with
a foreign drop endpoint would let K retire a payload in one operation.

The deeper owner tests also grew wasm memory during replay and
detached a cached JavaScript typed array. The runner now borrows a
fresh view of the current buffer after a call that can grow memory.

The first queue sweep left three capacity and rollback faults alive.
I factored the batch append into a helper taking the remaining slots,
then lent it a 16-byte arena with a single ticket already present.
A two-ticket batch fails after its first push, rolls that push back and
leaves room for a subsequent one-ticket retry. The new sweep refused
all 40 changes. The first mount sweep missed a skipped heap build and
a duplicate at the cut. Two ascending keys and a repeated first key
now detect both faults.

## Discarded runs

An incremental adapter test reused a Cargo build script that named the
previous static archive. It failed with `could not find native static
library resident_0dea547e…`. The check now cleans only resident_k
inside the disposable workspace before compiling the linked CLI.
All five audit regressions passed after that cleanup.

The first deliberately faulty binary search loop did not terminate.
The sweep now limits a wasm execution to five seconds. A targeted
mutation of saved dispatch survived the first run with output
`AssertionError: ('if saved: return 2\\tif saved: return 1', '149\\n', '')`.
A new test checks the decision itself, including an already dispatched
saved call. The first selector replay reported
`test_ses_resident_style_queries` failed before the short-input guard.

A second scratch tree compiled against the same Cargo target during
one exploratory run. Rustdoc reported the following errors.

```
error[E0463]: can't find crate for `exact_style`
error[E0463]: can't find crate for `exact_session`
```

I stopped that run's subsequent CLI build. The logs remain in
scratch/overlap. Use one Cargo workspace at a time per target.

## Explicit web fixture

The unfiltered suite leaves the web case ignored. I also ran both the stock
and linked fixtures executables with `--ignored --exact
source_moved_is_produced_by_its_web_fixture` and the prebuilt CLI.
Both stopped at `exact open web /`, before the style edit.
Each reported the following output with the scratch root shortened.

```
session/tests/fixtures.rs:161:18
cli.host-unsupported
`web` did not launch: Web launch: {"error":"ResolveMessage: Cannot find module '$TREE/node_modules/playwright-core' ...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out
```

This additional execution is excluded from the unfiltered totals.
