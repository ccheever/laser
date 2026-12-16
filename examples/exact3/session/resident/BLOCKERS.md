# Resident blockers

## File limits on compiler 3214567e

Line counts below are whole-file coverage withheld under PORTING.md.
A partially owned source still contributes zero completed lines.
The factory is a language and host interface issue. The other reductions
exercise missing providers or stock behavior. None is part of the
shipping graph or the green K replay. From the resident directory
with the lane environment set, `python3 -B repro/run.py factory`
runs the standalone factory reduction. The runner uses a temporary
copy under CARGO_TARGET_DIR and preserves the actual exit code.
History, selection and notes reductions append one function to the
eight-group assembly from joined.json.

### session/src/state.rs (1,492 lines)

The missing capability is a repeatable, application-bound engine
factory with a typed candidate lifetime. State::new accepts a boxed
closure that can capture arbitrary Rust state and return either an E
or a String. This is an open set of implementations. A named K
operation can dispatch a known visitor. A numeric registration still
needs the provider that owns the captured application, both engines
and their drop operations.

Running `laser check repro/factory.lsrk` exits 2 with
`K line 4: expected one typed field per line`. Even a scalar function
argument cannot be stored in a record. The desired interface is a
reusable registration and a checked result loan for each invocation.
The existing carrier launch and module factory records do not supply
this State<E> registry. NOTES.md specifies the requested join.

### session/src/state_tests.rs (1,436 lines)

The missing capability is the history owner's projection of a committed
turn, including the posted arrival. The test at line 1345 reads that
record. Running `python3 -B repro/run.py history` against the joined
graph exits 1 with `[LSR0102] unknown K function ses_record`. The
reduction requests one turn using the shared span. PLAN.md names the
operation. The provider still has to publish its typed result. The
31 Rust controls reach resident operations but do not replay every
input against K.

### session/tests/fixtures.rs (446 lines)

The immediate blocker is an authoritative matching diagnostic for
verify.incomplete. The pinned CLI and record.json disagree on the
actual field. Running `python3 -B repro/run.py fixture` compares the
differing suffixes and exits 1 with `0/1 passed` on all three arms.
The reduction preserves both strings from the stock output in
evidence.json. An upstream decision on the expected advice is needed
before exact replay can pass. The ignored web case is documented
separately below.

### session/src/state_tests/audit_regressions.rs (250 lines)

The missing capability is selection history for a held PresentedNode.
The test at line 193 checks identity before and after presentation.
Running `python3 -B repro/run.py selection` against the joined graph
exits 1 with `[LSR0102] unknown K function ses_select_history`.
SesShiftCapture records source edits. It does not resolve a selection
query at a journal turn. Five Rust controls pass, with selection still
evaluated in Rust.

### session/tests/notes_slice.rs (74 lines)

The missing capability is typed completion of an engine request.
Running `python3 -B repro/run.py notes` passes 1/1 on all three arms.
It shows the boundary directly. Post(Event) issues a request and
keeps Run pending until the engine supplies its verdict. Neither the
event index nor the socket sequence provides that value. The two Rust
controls compare 46 slice outcomes and exercise a reordered request
through a Unix socket. The protocol and CoreEngine still supply the
observations. A matching SesCompletion must carry the typed answer
and any new engine releases before those inputs can be replayed in K.

## Replacing State

At integration commit 03cc742837 the waits provider is present. There
is no history or selection group directory. PLAN.md assigns the missing
ses_record, ses_why, ses_between_call and ses_test_delivery operations
to history, and ses_select_history, ses_state_style and ses_studio to
selection. The Rust children of state.rs access the same private actor.
For example, state/replies.rs line 51 removes a ticket directly from
books.outstanding, and state/style.rs reads the between prefix and
appends source shifts after a call. record.rs reads the held work,
journal and revision history. The assignment excludes those files.
The new adapter routes their ticket operations to the same persistent K
index by replacing the collections at their declarations. The values at
those indices remain Rust objects. Source shifts, board and typed
journal access still need their owning groups.

The projected K actor needs a single owner for the engine generation,
typed event, reply and capability pools, the canonical bytes used for
checkpoint identity, and a candidate engine that can replay all turns.
The engine and selection owners must provide the corresponding typed
values or loans. An integer pool index alone cannot regenerate an
engine operation or check that its result equals the original turn.
K can reject a bad range or sequence the writes around a failed rebuild.
Rust currently constructs and runs the candidate, compares typed values
and executes file and engine effects. See NOTES.md for the precise joins.

## Uncredited tests

- state_tests.rs depends on live CoreEngine replay, exact journal inputs,
  private history and test fault hooks. Its control and linked runs
  exercise real resident decisions. The vector tape covers a subset.
- state_tests/audit_regressions.rs also needs the history of selections,
  typed edits, source rebinding and Studio board changes.
- tests/notes_slice.rs compares all slice steps through a socket, with a
  proxy that can reorder requests. Full resident replay needs the
  missing actor operations and their engine responses.
- tests/fixtures.rs requires CLI and host diagnostic production. At line
  151, every_session_id_is_produced_by_its_fixture fails on the stock
  pin. The actual verify.incomplete text adds “Or declare a bounded list
  type on the state slot, for example `state items: Item[256] = ...`.”
  The expected text ends after the slice example. The unmodified harness
  ignores source_moved_is_produced_by_its_web_fixture because it needs
  a Chromium carrier. The workspace has no playwright-core package.
  Installing a browser or changing a fixture is outside this lane.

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

A removed row leaves a free slot in the suffix of the K arena. Moving
a live row during search or compaction must preserve its original
slot. Returning the rank instead would move or drop the wrong Rust
capability. I used one-based slots and a separate live count. An
opaque foreign value loan with a checked drop endpoint would let K
retire the payload in the same operation.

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
