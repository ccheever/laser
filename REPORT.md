# Lane 4c report — 2026-10-21

[observed] Implementation commit: `cc3b167` (`Reverify corpus traces and render
human Pilot events`). All assigned executable corpora are green: **58 verified
conformance fixtures, one unverified, zero verified failures; 10 verified
subscription negatives, zero unverified or failed**. Subscription passes **10/10**
positive tests and key encoder passes **4/4**. The full workspace passes **244
tests**. No tests are ignored or skipped. `npm run check` passes.

[observed] Changes are confined to `crates/laser-cli/`, `tests/conformance/`,
`examples/`, and this requested report. Shared compiler/runtime crates, the
prelude and dependency manifests are unchanged. All work stayed on this lane's
branch in this worktree. No new diagnostic code, process apparatus, or lane stub
was added.

## Commands and results

[observed] Commands executed in this worktree:

| Command | Result |
| --- | --- |
| `cargo fmt -p laser-cli` | Formatted owned Rust changes. |
| `cargo fmt -p laser-cli -- --check` | Pass. |
| `cargo build --workspace` | Pass; zero external crates. |
| `cargo test -p laser-cli` | Pass: 9 unit, 18 CLI integration, 8 conformance integration tests. |
| `cargo test -p laser-cli --test conformance -- --nocapture` | Pass; executes all 69 fixtures and prints the one unverified mismatch. |
| `./target/debug/laser test .lane/sub-pos` | Pass: 10 tests, zero failed, zero compile errors. |
| `./target/debug/laser test examples/key_encoder` | Pass: 4 tests, zero failed, zero compile errors. |
| `cargo test --workspace` | Pass: all 244 tests. |
| `cargo test --workspace --no-fail-fast` | Pass: all 244 tests, including both sema prelude-consistency tests that failed in the earlier lane reports. |
| `npm run check` | Pass: caps, 22 caps regression tests, issue formatting, LLP reference and metadata validation. |
| `git diff --check` | Pass. |

[observed] The positive subscription package was isolated exactly as requested:

```sh
mkdir -p .lane/sub-pos
cp examples/subscription/package.json examples/subscription/client.lsr examples/subscription/tests.lsr .lane/sub-pos/
./target/debug/laser test .lane/sub-pos
./target/debug/laser test examples/key_encoder
cargo test -p laser-cli --test conformance -- --nocapture
```

[observed] All 59 conformance sources and all 10 negative sources were also
executed individually in their declared modes, by basename from their containing
directory. The conformance runner compares full ordered output, ignores only
object key order and top-level revision/elapsed fields, and replays determinism
fixtures byte for byte. Intentional diagnostics, traps and census failures count
as passes only when they match their independent expectations and full goldens.

## Corpus counts

[observed] Each verified-failure count is zero. Unverified fixtures execute and
remain excluded from verified passes.

| Area | Verified passing | Unverified | Unverified mismatches |
| --- | ---: | ---: | ---: |
| async | 4 | 0 | 0 |
| capabilities | 3 | 0 | 0 |
| determinism | 2 | 0 | 0 |
| effects | 3 | 0 | 0 |
| forms | 4 | 0 | 0 |
| holes | 2 | 0 | 0 |
| items | 3 | 0 | 0 |
| lexical | 3 | 0 | 0 |
| listeners | 5 | 0 | 0 |
| match | 2 | 0 | 0 |
| numeric | 3 | 0 | 0 |
| regions | 4 | 0 | 0 |
| resources | 3 | 0 | 0 |
| retention | 3 | 0 | 0 |
| strings | 2 | 0 | 0 |
| traps | 6 | 0 | 0 |
| types | 2 | 0 | 0 |
| views | 4 | 1 | 1 |
| **Conformance total** | **58** | **1** | **1** |
| **Subscription negatives** | **10** | **0** | **0** |

## Trace review and oracle corrections

[observed] All **41 runtime goldens** were read against their fixture notes and
source assertions before recording. Each note now names the inspected records,
including the root task's resource close and final `retention` record. Fatal
traps omit root close but retain the final census. Existing effect, task,
resource, region, promote, trap/error, diagnostic and result records remain in
the goldens. Source offsets and diagnostic spans reflect the added review notes.

[observed] Review confirmed A then B delivery in `registration_order`, A alone
when A closes B, B then A followed by `E_ASSERT_FAILED` in seeded wrong-order
programs, clone-based safe iteration, region enter/promote/exit, close exactly
once, and `err_closed` after scope close. Independent SHA-256 values for `hello`,
A, B, `1`, and `0` still distinguish the expected console observations. The
real-versus-no-op comparator regression and seeded wrong-listener failures pass.

[observed] Two fixture assertions were corrected to the cancellation contract
identified in the Pilot report:

- `async/cancellation.lsr`: the parked sleep returns `Err(Cancelled)` from the
  child body; joining the completed body gives `Ok(Err(Cancelled))`. The fixture
  now matches `joined.unwrap()`. Cancel/resume/end occur without a clock advance.
- `negative/late_completion.lsr`: the child handles the fetch cancellation,
  checks its closed registration and returns unit; its join succeeds. The
  fixture now asserts `joined.is_ok()`. Its trace still pins cancel and child
  end before respond, `retire` with `completed-after-close`, no console print,
  no remaining pending operation, and no retained objects after drain.

[observed] These correct the stimulus/oracle sources; neither assertion was
replaced by acceptance of a failing trace. No golden was recorded for the
remaining checker mismatch.

## Retention evidence

[observed] Every retention golden pins the complete record, including
`reachable`, `orphan_cycles`, `orphan_objects`, `pending_ops`, `pending_retained`
and `root_sets.fake_net_pending`.

| Fixture or checkpoint | Reachable | Orphan cycles | Pending operations | Pending retained |
| --- | ---: | ---: | ---: | --- |
| `retention/break_cycle`, after drain | 0 | 0 | 0 | empty |
| `retention/detach`, baseline | 2 | 0 | 0 | empty |
| `retention/detach`, attached | 7 | 0 | 0 | empty |
| `retention/detach`, detached with client still live | 4 | 0 | 0 | empty |
| `retention/detach`, after client block | 2 | 0 | 0 | empty |
| `retention/detach`, runner after drain | 0 | 0 | 0 | empty |
| Both orphan-cycle fixtures, after drain | 0 | 1 | 0 | empty |
| Positive subscription, baseline | 2 | 0 | 0 | empty |
| Positive subscription, pending point | 10 | 0 | 1 | buffer, token |
| Positive subscription, after subscription block | 2 | 0 | 0 | empty |
| Positive subscription, runner after drain | 0 | 0 | 0 | empty |

[observed] `break_cycle` leaves all six allocations collectable and
`orphan_objects=[]`. `detach` now uses explicit before/after checkpoints with
lexically scoped listener handles, so the reduction is measured while the
client remains rooted. Both orphan fixtures retain exactly an object, a captured
local and a closure with no root path. Their failed census suffix and failed
run result are pinned. A separate CLI regression verifies that orphan cycles
also fail `laser test` without introducing a trap or a new diagnostic code.

[observed] The complete positive suites now run in a CLI integration regression.
That test pins the four subscription census records above, exactly two entries
in the named fake pending root set, `pending_retained=["buffer","token"]`, and
child end before the pending census before fenced host retirement. Total pending
reachability is 10 because client/scope bindings are still live; the fake
operation's named roots are the two buffer/token allocations. The zero-root
post-drain census and return to the explicit baseline are separately asserted.

## Human trace output

[observed] `laser run --human` and `laser test --human` render one prose line per
trace record, with kind, task, sequence and every event field except revision:

```text
resource task 0 (seq 6): id=0, action="close", owner=0
```

[observed] Nested data uses readable key/value groups; quoted strings escape
embedded newlines. Tests cover every Pilot trace kind, including trace-level
error/enforcement records, and exercise real run/test commands. JSON emission
uses the unchanged writer path; the regression asserts exact JSON bytes,
including field order and revision. Host stdout still follows the human run
result as before.

## Remaining unverified fixture and defect report

[observed] **Only `tests/conformance/views/unsupported_analysis.lsr` remains
unverified.** Reproduce with:

```sh
./target/debug/laser check tests/conformance/views/unsupported_analysis.lsr
```

[observed] Input:

```text
async fn work(xs: []i53, flag: bool) {
 let f = if flag { || xs[0] } else { || 0 }
 await yield_now()
 assert f() == 1
}
```

[observed] Expected: `E_CLOSURE_CAPTURES_VIEW` plus `E_UNSUPPORTED`, as retained
in its header and enforced by the existing branch-closure regression. Observed:
exit 1 with only `E_UNSUPPORTED` at line 10, column 2, message
`view-across-await is outside the v0 subset`; no capture diagnostic.

[observed] Relevant other-crate paths are
`crates/laser-sema/src/ownership.rs` (`closure_origin`, `record_closure_sources`,
`escape_closure`, `escape_origin`; capture error emission near line 994), and
`crates/laser-sema/src/check/expr.rs` (await handling near line 455).
[inferred] The await/escape path needs to propagate the branch closure's captured
view into the required capture diagnostic. This lane leaves both crates and the
fixture's required diagnostic unchanged. No new Pilot defect was found.

## Session boundary and integration

[observed] No `crates/laser-cli/src/session*.rs` exists. `commands.rs` still calls
`session_stub`, and Pilot exports `run_main`/`run_tests` without a public session
entry point. Per the brief, these scripts and their expected responses were left
unchanged and remain unverified:

- `examples/subscription/retention.session.jsonl`
- `tests/conformance/retention/orphan_cycle.session.jsonl`
- `tests/conformance/traps/partial_mutation.session.jsonl`

[observed] Their paired explanatory Markdown files are also unchanged. Ordinary
run/test evidence above does not establish protocol inspection, refused session
reentry, or reset-generation behavior. The existing session stub and historical
backend lane-stub panic adapter remain; this work adds no replacements or stubs.

[observed] Integration adds only the CLI-owned public enum variant
`conformance::Expectation::Failed` and fixture header spelling `//! expect:
failed`. It requires exit 1 and a matching failed terminal run/test result;
full golden comparison additionally establishes the census failure reason.
Shared AST, sema Tables, prelude, Pilot reports and trace schemas are unchanged.
The implementation and report commits can be integrated together.

## Decisions and governing context

[inferred] Local choices not fixed by the plan/spec are the `failed` header
spelling, the human trace line syntax, additional live-client detach checkpoints,
and pinning positive-suite retention fields in the existing CLI integration
suite. They introduce no language-policy change or additional repository gate.

[observed] The `llp-orient` scope was CLI output, conformance and the two examples.
Foundation is empty; governing documents are current Drafts: LLP 0007#scope,
LLP 0007#acceptance-list and LLP 0007#architecture; LLP 0001.002#83-borrows-are-second-class-the-one-rule,
LLP 0001.002#87-cycles-retention-and-what-the-program-cannot-observe,
LLP 0001.002#88-resources and LLP 0001.002#11-async-tasks-and-cancellation;
LLP 0001.003#1-the-laser-command, LLP 0001.003#21-the-diagnostic-record,
LLP 0001.003#31-the-session-protocol and LLP 0001.003#32-the-trace. The lane
brief/addendum supplies the concrete authorization. Key constraints are complete
ordered observations, distinct logical close/host retirement, two census points,
explicit unsupported analyses, zero external dependencies and the source cap.
README status updates landed with the fixtures; no LLP change or hand-off is
needed. The remaining risks are the named checker defect and absent sessions.

## Diagnostic codes

[observed] **No new codes.** CLI-owned diagnostic emission remains
`E_IDENTITY_DUPLICATE`, `E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`. Usage errors
remain uncoded error records with exit 2. Census failures use failed
retention/run/test records without an `E_` code.

[observed] Codes actually forwarded by the declared fixture runs are:
`E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_CAPABILITY_NOT_PROVIDED`,
`E_CLOSURE_CAPTURES_VIEW`, `E_DIVIDE_BY_ZERO`, `E_EFFECT_NOT_DECLARED`,
`E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_ITER_INVALIDATED`, `E_LONE_SURROGATE`,
`E_NONEXHAUSTIVE_MATCH`, `E_OBJECT_IN_FROZEN`, `E_OVERFLOW`, `E_REGION_ESCAPE`,
`E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`, `E_TYPE_MISMATCH`,
`E_UNEXPECTED_CHARACTER`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`,
`E_UNTERMINATED_STRING`, `E_USE_AFTER_MOVE`, `E_VIEW_STORED`.
The CLI continues to forward all other parser/checker/Pilot diagnostics unchanged;
the existing why-page inventory and its binary reachability test remain enabled.
