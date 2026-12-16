# Session checks

## Friction

### Long documents

The public Body::parse takes &str. Its length can exceed a single u32
on native Rust, as can the seven-word rows and the canonical packet.
The pinned compiler rejects the direct wide offset in narrow.lsrk.

```text
pub fn narrow(s: Slice[u8], at: u64) -> u8:
	return s[at]
```

`laser check narrow.lsrk` reports

```text
[LSR0105] Error line 2:2 (45..57): storage index or extent: expected `u32`, found `u64`
```

I used checked u32 windows and u64 size calculations. A segmented tape,
packet and tokenizer with carry for escapes and numbers would be needed
for unlimited native input. A wide index alone would not solve Wasm.
The adapter still cannot project such a document.

### Retained arenas

Table.hits and Table.errors must survive independent calls from a mutex
shared between threads. In log.lsrk the attempted form was

```text
@export_abi
pub fn append(edit hits: Arena[u64], id: u64) -> bool:
	return hits.push(id)
```

`laser build log.lsrk --release --lean --emit-abi . --static-lib liblog.a`
reported `log.append  no ensures requested` and no diagnostic, with no
callable append in log.rs. I wanted a generated, movable, exclusively
borrowed owner for the combined portable library. I used K-owned log
positions and caller-lent storage at the adapter. The typed engine
objects stay in the host for the existing driver.

### Joined Wasm replay

The lead uses a custom 1 MiB stack to run all groups' tests. The
following small consumer for Table.hits imports unchanged shared files.

```text
from "types.lsrk" import SesHit
from "hits.lsrk" import ses_hit_append

pub fn test_ses_repro() -> bool:
	var log: Arena[SesHit]=arena_new(0)
	return ses_hit_append(edit hits: log,event: 1,work: 2,reply: 3)
```

`laser build imported.lsrk --lean --release --target=wasm32 --wasm-ld-arg -zstack-size=1048576 -o imported.wasm` returned

```text
error: Wasm arena loans between modules exclude custom shims and linker arguments
```

I wanted checked arena imports with the lead's stack size. Keep the
imports for standalone builds. In the joined graph, include both short
shared function bodies once next to their callers, preserving shared
record identity and the existing stack setting.

## Joined library

The full 16-group graph at aa4e82d684 stops at origin/policy.lsrk:44.
The transport function acquired an editable scan and three flags. The
caller still supplies two arguments. The compiler reports

```text
$BUILD/session.lsrk: K line 14717: ses_under_root mutates scan. Use `edit scan:` at the call
```

See oracle/joins.json. Only the lead and those groups may change that
interface. The eight groups through editing build on both targets.

## Harness and repository checks

The first direct scratch rustc probe omitted a dynamic dependency
directory. Both errors went away after including the Cargo artifact
directories for rlib and dylib. The full comparison uses cargo rustc.

```text
error[E0463]: can't find crate for `exact_engine_api`
error[E0463]: can't find crate for `exact_session`
error: aborting due to 2 previous errors
```

Python resolved an imported function in the original test double
instead of the module. The installer test now patches the module
explicitly and the installer and child-count tests pass.

```text
AttributeError: <function install ...> does not have the attribute 'overlays'
```

The repository command `npm run check` passed all seven budget
categories, then exceeded its cumulative time allowance.

```text
caps tests: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
issues: spawnSync /opt/homebrew/Cellar/node@24/24.21.0_1/bin/node ETIMEDOUT
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
4 check(s) failed in 60.04s.
```

Rerunning the remaining commands individually gave the following
results without changing the check scripts.

```text
22/22 passed
caps tests exit 0
Issue format passed.
issues exit 0
ref-check: ok — 337 LLP docs, 2371 refs in 66363 files, 0 errors, 0 unchecked
LLP exit 0
```

## Darwin socket path and nested test results

Before shortening TMPDIR, the first stock run passed 214 tests, failed
229 and ignored 76. It printed 134 SUN_LEN diagnostics. The previous
parser also failed while separating the 14 failing filtered children.
See oracle/long-socket.json for all summary lines and failed test names.

```text
called `Result::unwrap()` on an `Err` value: "$LANE_ROOT/scratch/512x493u/exact-sock-0efd5674d452b348: path must be shorter than SUN_LEN"
oracle/counts.py:25 assert child["failed"]==len(child["cases_failed"])
AssertionError
```

The stock claim adds a pid and nanoseconds before binding. Use a
two-character temporary directory under the target parent. Test status
lines can interleave across a parent and its child. Count final failure
lists against the immediately following libtest summaries, retaining
multiplicity, names and separate child totals. The captured log and a
synthetic interleaved case both passed this accounting. The first run
never installed K. The repeat reused the scratch workspace after
checking session/src, session/tests and Cargo.lock against the pin.

## Integration at 9103dc16d5

The earlier origin call now has a resolved-root helper in the lead
assembly. The current 17-group join stops earlier while checking
editing's unmodified Forma dependency. The message is

```text
Join failed vendor/forma/edit/packet.lsrk
```

The SHA-256 prefix of the editing copy is 6ddaf3223a07. The current
Forma source starts f0308db48dbd. See oracle/steer-join.json. The
subset through jobs builds for both targets. The dependency refresh
belongs to editing. No sibling source was changed by this group.

### Carrier constructor in the standalone build

After moving the carrier counter into the shared record, the test
suite still used its constructor. The standalone library first gave

```text
session.lsrk: K line 10: [LSR0202] unused import `ses_asks_new` from module `ask_count` (Go/Roc hygiene rule)
```

The production function now initializes the next observation with
ses_asks_new, reads the previous value and publishes the candidate
only when ses_asks_observe counts the request.

## Host checks after the shared-record changes

The stock controls use the same pinned workspace as the linked run.
The short directory removed the socket errors. Playwright Core 1.65.2
was unavailable locally. The brief prohibits installation. Five session
web host failures include the following diagnostic.

```text
Refused { code: NoHost, message: "`web` did not launch: Web launch: ... Cannot find module '$ORACLE/node_modules/playwright-core' ..."}
```

Other stock failures include selection ambiguity, Notes and record
fixture differences and the verifier's static inventory. Examples follow.
The unfiltered failure text and names are under stock and rung3 in
evidence.json. Nested filtered tests have separate counts.

```text
the first badge must be selectable
Absent { reason: Ambiguous }
unlisted non-test statics in 5-crate runtime:
engine/core-link/src/development.rs:14: unlisted static `ACCOUNT_SOURCES`
```

After integration, `npm run check` passed the seven budgets, 22 regression
tests and issue formatting, then reported

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.02s.
```

The standalone `python3 -B ref-check` command finished with

```text
ref-check: ok — 337 LLP docs, 2475 refs in 74445 files, 0 errors, 0 unchecked
```

The last combined retry at 31a620780c reached the same four
timeout messages and 60.04-second total as the first command above.
The budget scan passed. Repeating the remaining commands separately
gave 22/22, issue format passed, and the same 2,475 checked references
with no errors or unchecked references.

## Compiler handoff on Update 7

**session/src/test_faults.rs, 312 lines held at partial.** The missing
capability is a retained, exclusively borrowable arena in the portable
binding. The resident and driver need to keep engine objects reachable
through the same table between calls. The shared SesHit rows hold
references. The platform mutex and state.test_delivery remain host
calls. The native single-owner mode has a different module and entry
contract from the joined library. K retains the indices, payloads,
credits and error bytes in caller loans. The lead request is in NOTES.md.

I built [repro/log.lsrk](repro/log.lsrk) on 3214567e with the static
library command above. The build succeeded and printed
`log.append  no ensures requested`. Searching the generated log.rs for
`pub fn append` found no binding. The caller cannot lend the same arena
back to the portable entry on a later invocation.

### Baseline before handoff.lsrk

[The pre-edit comparison](oracle/update7-before.json) exited 1. Stock
session passed 427 and failed 16. Linked passed 424 and failed 19.
The verifier and host matched. The three additional session failures
reported the following in carried_tests.rs and close_tests.rs.

```text
188:69 called `Option::unwrap()` on a `None` value
280:5 the real carrier finished writing
121:13 resident did not accept
```

I repeated the three exact tests together on the unchanged linked copy
with one parent test thread. All three passed, with 287 filtered out.
The unfiltered mismatch remains recorded. Subsequent whole comparisons
use the same one-thread argument on each side. Child processes inherit
no RUST_TEST_THREADS override.

### Editable grouped parameters

In ses_checks_unmet I wrote `edit ends, ids: Slice[u32]`. The compiler
treated ids as a read-only input.

```text
[LSR1003] cannot `.take_mut(...)` on read-only `Slice`
[LSR0107] parameter mode mismatch for `ids` of `ses_checks_unmet`: passed `InOut`, expected `In`
```

I now write `edit ends: Slice[u32], edit ids: Slice[u32]`. A diagnostic
at the parameter list would make the scope of edit clearer.

**session/src/request_json.rs, 274 lines held at partial.** The missing
capability is a segmented byte and row owner with a cursor that survives
window changes in the shared parser and canonical packet. I reran
`laser check` on [repro/narrow.lsrk](repro/narrow.lsrk) on 3214567e.

```text
[LSR0105] Error line 2:2 (45..57): storage index or extent: expected `u32`, found `u64`
```

A public diagnostic can now span many loans. Parsing still has to
preserve a partially read escape, decimal or object key and retain the
full document's sibling links. A long native str or a smaller document
with too many seven-word nodes can exceed a loan. The reproducer shows
the single-loan limit. A paged cursor is an open implementation and
shared-interface request. This is not a claim that K cannot implement
paging.

### SesBody argument passing

In the first isolated native probe the Rust visitor passed a row by
value. The generated field writer borrows the 24-byte record.

```text
error[E0308]: mismatched types
expected `&SesBody`, found `SesBody`
```

The probe and production visitor now pass &row. Naming the borrow
in the K declaration would make it easier to predict the generated
Rust signature.

### Final joined and repository checks on 3214567e

The full 17-group [joined check](oracle/steer-join.json) at 31a620780c
again stopped with `Join failed vendor/forma/edit/packet.lsrk` in
editing. The seven-group subset through jobs passed on both targets,
with 3,537 approved and 2,365 residual sites per target. All 49 record
round trips passed. The extra files did not change the shared layouts.

`npm run check` passed the budgets, 22 of 22 cap tests and issue
formatting. The aggregate command exited 1 with the following output.

```text
LLP references and metadata: spawnSync python3 ETIMEDOUT
Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.
```

Running the same reference checker separately gave the following.

```text
ref-check: ok — 337 LLP docs, 2475 refs in 74465 files, 0 errors, 0 unchecked
```
