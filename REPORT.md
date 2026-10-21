# i3-corpus report — 2026-10-21

## Scope and orientation

[observed] Read `.lane/common.md`, `.lane/brief.md`, and attempted the requested
`.lane/addendum-pass2.md`; the addendum is absent. Read the available iteration
three reports, governing RFC including its panel disposition, LLP 0007 P26–P31,
the prelude, LLP 0001.018 §§2–3/6, and LLP 0001.011 §6. Applied `llp-orient`
and `style`: foundation is empty and governing documents remain Draft.
Active constraints are LLP 0001.019 §§1–5, especially reservation lifetime,
first-touch read acquisition, explicit nominal shaping, declaration authority,
and child isolation. Withdrawn rules were not reinstated. Orientation handoff:
none; the integration gaps below need their existing owners.

[observed] Work stayed in this worktree. No agents, other machines, branches,
stashes, pushes, external dependencies, or process apparatus were used.
Changes are confined to `tests/conformance/`, `examples/`, CLI test programs,
and this report. No compiler or CLI production code changed. Checkpoint:
`a3e85d9` (`test: add composition corpus and application examples`). The final
commit adds the documentation and this report.

## Delivered and verified

[observed] Added **33 corpus inputs**, of which **32 pass as verified fixtures**
and **one is explicitly unverified**. Main corpus totals are **130 verified,
one unverified, zero verified failures**; the 12 independent subscription
counterexamples also pass. The unverified input retains expected success and
reports its mismatch; it is never counted as a passing pending-I/O test.

| Area added | Coverage |
| --- | --- |
| Views: 10 | Message.header and last-use release; storage/await refusal; other parameter and handle-crossing origins; live alias write; queued return listener; Slice/sub/Cursor; take and peek bounds |
| Read: 9 | Alias write, reentrant listener, inout helper, default-mode escape, cloned nested handle, live exclusive callback, private receiver inference, canonical redundant-read parameter, unread sibling and scope release |
| Shapes: 6 | Rename/nested/chained projections and generated From; nominal mismatch; patch apply/JSON omission/null/unknown/null-on-required/list replacement/encoding; derived sync and async `?`; ambiguity and missing conversion |
| Interfaces: 4 | Accepted bounded callback, excluded net capture, Trait.of retaining receiver authority, nested unbounded callback footprint |
| Instances: 4 | Closure entry refusal, nested object message refusal, checked mutation/fault/Closed/restart, unverified pending-write/read falsifier |

[observed] Added six Rust CLI tests in the existing `iteration2.rs` binary.
They check the real W_READ_REDUNDANT producer/rewrite and canonical result;
generated source for three projection declarations, a patch, enum From, and
Trait.of; derived purity and unknown callback footprints; all three changed/new
example suites plus unchanged old-client behavior before/after evolution;
child parent-root preservation and the exact pending-I/O blocker; and actual
Slice backing identity via a checked Pilot session. The latter proves both
slices share the original Arc and a subrange retains all six backing bytes.
No unchecked evaluation or manufactured checker tables are used.

[observed] The existing interface test continues to require seven facets,
byte-stable repeated output, the canonical hash, an unchanged hash after a
body-only edit, and a changed hash after an authority edit. Existing CLI live
session coverage verifies the separate child trap trace, retained restart
incarnations, replayable retrieval, and a usable parent. These tests all pass.

[observed] Reviewed all 17 new runtime traces against their notes before
recording goldens. The 72 inherited runtime goldens replay unchanged, for
**89 total** (81 main corpus, eight subscription negatives). Notable evidence:

- Return delivery records reservation, notification, then E_ACCESS_CONFLICT
  before first caller use. The fixture's explicit Notifications resource queues
  listeners during the call and delivers them through return-scope cleanup.
- Read listener delivery records first-touch reservation, notification, then
  E_ACCESS_CONFLICT. An exclusive callback conflicts at read acquisition.
- Projection observation contains only title, the nested public author name,
  and renamed count; no secret field appears.
- Child fault produces Trapped with no abandoned obligations, then Closed,
  then a working restart. Live/reachable parent counts stay **6 → 6**, pending
  operations **0 → 0**, and root sets/cycles are identical. Temporary result
  cells increase collectable allocations, which are not claimed unchanged.
- Trap epilogues are preserved as observed, including live guards where present;
  a fatal trap is not relabelled as orderly application cleanup.

## Examples and field-evolution count

[observed] `examples/data_module` now has an explicit value Article, public
ArticleCard projection, and ArticleEdit selecting title/body. Six original tests
retain their behavioral assertions and exact input fixtures, with ArticleCard
as the public decoder type. A seventh test decodes/applies a patch, preserves
omitted body, rejects editing slug, and pins public JSON excluding body.
DataError derives From; `?` carries NetError from origin narrowing and fetch,
and JsonError from decoding. Every variant now has a distinct single payload;
HttpStatus, UnknownSource, and BadArguments replace inline/unit payloads.

[observed] `examples/field_evolution` has four tests covering nullable bio
through JSON patch ingress, validation, fake-filesystem storage, public
projection, old-client edit/response, and UI state. Invalid length and private
field edits leave storage unchanged. The CLI regression reverses the new field
in a temporary package and executes the **identical legacy.lsr** before and
after, requiring the same response bytes and name-only edit behavior.

[observed] Exactly **three type declarations** change: Profile, PublicProfile,
ProfileEdit. **Two additional function declarations** change: initial supplies
None and validate enforces the 80-Unicode-scalar maximum. Thus the production
total is **five declarations**, not the RFC's literal target of three. New
behavioral tests are additional work; the old-client test is unchanged.
Persistence, submit, form, UiState, LegacyProfile, and their type-derived
schemas need no new field list or duplicated validation. This is evidence
against counting the whole feature as three declarations.

[observed] `examples/worker` has four tests: successful state accumulation,
restart after partial mutation from the unchanged good initializer (total 10),
escalation at two faults, and expiration of the fault window. The supervisor
owns and closes its child; an escalation stops remaining requests. Its report
retains abandoned IDs and escalates immediately if any appear, but the current
synchronous worker tests do not produce those IDs.

## Missing or blocked acceptance work

### Pending child I/O: fixed handler contract prevents the full falsifier

[observed] Reproducer:

```sh
./target/debug/laser check tests/conformance/instances/pending_fault.lsr
```

[observed] This complete intended Laser test mutates child state, starts a
pending POST and GET, yields to submit them, asserts two pending operations,
then traps. It asserts parent survival, empty abandoned list, Closed fencing,
and restart. **Expected by the corpus brief:** it checks and runs so the child
trace can prove retirement. **Observed:** exactly one E_TYPE_MISMATCH at
Instance.spawn: expected synchronous `fn(inout ChildState, Frozen<...>)`, found
`async fn(...)`. It does not execute.

[observed] Contract sites: `std/prelude.lsr:464` and
`crates/laser-sema/src/builtins_data.rs:19`. The latter mirrors the former.
The runtime defense fixture at
`crates/laser-pilot/src/eval/composition_tests.rs` already uses an unchecked
async handler and proves only runtime defense, as the wire report states.
`crates/laser-pilot/src/instances.rs:531` also records that Dir.read is
synchronous. Attempting asynchronous resource cleanup inside the synchronous
handler instead is rejected with E_AWAIT_OUTSIDE_ASYNC. This lane did not
change the prelude or bypass checking.

[inferred] Integration must resolve the synchronous-handler versus async-I/O
requirement with the contract owner. Then promote pending_fault to test mode,
inspect `instance_trace` for pending write/read retirement, assert no child
cleanup ran, and record a real golden. A lost-acknowledgement variant must
likewise remain unclaimed until checked execution can expose its abandoned
RecoveryId. The checked fault/restart fixture is explicitly narrower.

### Private inferred receiver is not visible in query interface

[observed] Reproducer:

```sh
./target/debug/laser query interface tests/conformance/read/inferred_receiver.lsr:State.get
./target/debug/laser query context tests/conformance/read/inferred_receiver.lsr:State.get
```

[observed] **Expected by the brief:** interface output exposes inferred read
self. **Observed:** interface has `facets: {}`, `summary_hash: null`, and
`summary_status: unknown`; context has `pure: true` from the checker. The
method checks when called through read and executes with nested read
reservations. `crates/laser-sema/src/check/authority.rs:300` skips private
function summaries; `crates/laser-cli/src/interface.rs:88` only publishes a
supplied summary. This is a query-coverage gap, not evidence that receiver
inference failed. No expected complete summary was replaced by a fake one.

[observed] Other scope limits: no native process/copy/latency measurement,
structural-record comparison arm, TypeScript control, old persisted-record
migration, rendered UI, or agent-productivity result. Those are not established
by this Pilot corpus. No new LANE-STUB was added.

## Decisions and shared interfaces

[inferred] Choices where the brief left application policy open:

- Keep the existing four-field data-module wire response as ArticleCard;
  Article's additional body is internal. Decode the response projection
  directly and use generated From when projecting actual stored Article data.
- Make every DataError variant a distinct single payload to satisfy derive,
  preserving Net/Json names and error behavior while changing Http/Arguments/
  UnknownSource construction and matching.
- Bio is nullable, editable, public only in the selected new projection, and
  limited to 80 Unicode scalars. LegacyProfile preserves the old closed wire
  response. Missing bio in old stored JSON is not automatically migrated.
- Worker windows start at supervisor creation and reset on the first fault
  at/after expiry. Zero window expires each time; zero threshold escalates on
  the first fault. Restart always uses the same good init and never replays
  external writes. Abandoned IDs trigger escalation and remain in the report.
- Preserve the pending-I/O desired-success input as unverified check mode,
  instead of inventing a golden or treating contract rejection as fulfillment.
- Check W_READ_REDUNDANT on a temporary pre-format copy of the canonical
  fixture so formatting does not erase the very warning being tested.

[observed] Shared compiler interfaces changed: **none** in laser-core, ast.rs,
tables.rs, types.rs, or std/prelude.lsr. No CLI protocol, runner API, expectation
syntax, package discovery policy, or diagnostic producer changed. The only
existing example API changes are Article's form/body, the new projection/patch,
and DataError payload records described above.

## Verification

[observed] Final validation:

| Command | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Pass |
| `cargo build --workspace` | Pass |
| `cargo test -p laser-cli --no-fail-fast` | 108 passed, zero failed; one pre-existing manual budget test ignored |
| `cargo test --workspace --no-fail-fast` | 512 passed, zero failed; the same one ignored; doc tests pass |
| `cargo test -p laser-cli --test conformance -- --nocapture` | 130 verified passes, one unverified mismatch, zero verified failures; 12 subscription negatives pass |
| `laser test examples/subscription` | 15 passed |
| `laser test examples/key_encoder` | 4 passed |
| `laser test examples/data_module` | 7 passed |
| `laser test examples/field_evolution` | 4 passed |
| `laser test examples/worker` | 4 passed |
| `laser run examples/data_module --records <path>` | Success; original four-field JSON bytes |
| `npm run check` | Pass: caps, 22 caps regressions, issues, LLP validation |
| `git diff --check` | Pass |

[observed] Ran laser fmt on all 40 added/modified Laser files (33 new fixtures,
five new example sources, two modified data-module sources); a final fmt --check
pass preserves their IDs and contents. No inherited malformed lexical fixture
was rewritten. New files were staged before npm run check so tracked-file checks
include them. Before both commits, built the workspace and tested laser-cli.
Local logs under ignored `.lane/` reproduce command results but are not required
integration artifacts.

## Corpus counts

[observed] Counts below include the one unverified check input; subtract it
from the check column for verified counts. Subscription negatives are separate:
four check, five run, three test. Rust test totals include aggregate runners,
not one Rust function per fixture.

| Area | Check | Run | Test | Unverified |
| --- | ---: | ---: | ---: | ---: |
| assertions | 0 | 1 | 0 | 0 |
| async | 0 | 0 | 5 | 0 |
| capabilities | 2 | 0 | 3 | 0 |
| collections | 1 | 0 | 4 | 0 |
| contracts | 0 | 2 | 1 | 0 |
| determinism | 0 | 3 | 0 | 0 |
| divergences | 3 | 0 | 0 | 0 |
| effects | 3 | 0 | 0 | 0 |
| forms | 3 | 1 | 1 | 0 |
| holes | 0 | 1 | 1 | 0 |
| instances | 3 | 0 | 1 | 1 |
| interfaces | 2 | 0 | 2 | 0 |
| items | 3 | 1 | 1 | 0 |
| json | 1 | 0 | 8 | 0 |
| lexical | 3 | 0 | 0 | 0 |
| listeners | 0 | 0 | 5 | 0 |
| match | 1 | 1 | 0 | 0 |
| newtypes | 1 | 1 | 1 | 0 |
| numeric | 0 | 3 | 4 | 0 |
| read | 4 | 0 | 5 | 0 |
| regions | 3 | 1 | 0 | 0 |
| resources | 1 | 1 | 1 | 0 |
| retention | 0 | 2 | 1 | 0 |
| shapes | 3 | 0 | 3 | 0 |
| strings | 1 | 1 | 1 | 0 |
| traps | 0 | 6 | 0 | 0 |
| types | 1 | 1 | 0 | 0 |
| views | 11 | 0 | 7 | 0 |
| **Total** | **50** | **26** | **55** | **1** |

## Diagnostics and integration

[observed] **No new diagnostic code or producer.** New fixtures/CLI checks
exercise E_ACCESS_CONFLICT, E_AMBIGUOUS_FROM, E_ASSERT_FAILED,
E_CAPTURE_AUTHORITY, E_INDEX_OUT_OF_RANGE, E_INVALID_TRY, E_MISSING_BOUND,
E_OBJECT_ACROSS_INSTANCE, E_OBJECT_IN_FROZEN, E_READ_ESCAPE, E_READ_WRITE,
E_TYPE_MISMATCH, E_VIEW_ACROSS_AWAIT, E_VIEW_ORIGIN, E_VIEW_STORED, and
W_READ_REDUNDANT. JsonError.Shape and Fault.Trapped/Closed are values.

[observed] Exact diagnostic multisets are preserved: stored-view construction
produces three E_VIEW_STORED diagnostics, the inout helper produces two
E_READ_WRITE diagnostics, ambiguous From additionally produces E_MISSING_BOUND,
and the forbidden message additionally produces E_OBJECT_IN_FROZEN. No broad
matcher hides these additional diagnostics. The temporary async-cleanup probe
also produced E_AWAIT_OUTSIDE_ASYNC and was not presented as accepted source.
Existing corpus vocabulary additionally includes E_ARITY,
E_CAPABILITY_NOT_PROVIDED, E_CLOSURE_CAPTURES_VIEW, E_CONTRACT,
E_DIVIDE_BY_ZERO, E_EFFECT_NOT_DECLARED, E_FORGED_CAPABILITY,
E_ITER_INVALIDATED, E_LONE_SURROGATE, E_NONEXHAUSTIVE_MATCH, E_OVERFLOW,
E_REFINEMENT, E_REGION_ESCAPE, E_RESOURCE_IN_REGION, E_RESOURCE_UNCLOSED,
E_RESULT_DISCARDED, E_UNEXPECTED_CHARACTER, E_UNRESOLVED_NAME, E_UNSUPPORTED,
E_UNTERMINATED_STRING, E_USE_AFTER_MOVE, and W_CONTRACT_ASSERTED_NOT_PROVED.

[observed] Integrate checkpoint a3e85d9 and the final report/docs commit together
atop the already-wired implementation. Keep source/golden pairs together and
retain the explicit unverified status until the handler contract is resolved.
The private-interface query gap is separate. All assigned work possible within
the ownership fence is delivered; the full pending-I/O falsifier and private
interface facet exposure remain blocked as documented, rather than claimed done.
