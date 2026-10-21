# Lane 5 report — 2026-10-21

[observed] Implemented the session protocol, queries, diagnostic-page coverage,
and measurements in this worktree. The lane's CLI and Pilot tests pass. Full
workspace acceptance remains blocked by two pre-existing sema/prelude failures
and the subscription evaluator integration defects described below. No evaluator,
checker, prelude, or subscription source file was changed.

## What works and how to verify it

- `cargo build --workspace`: passes, with no new dependencies.
- `cargo test -p laser-cli`: passes; the performance test is ignored by default.
- `cargo test -p laser-pilot`: 63 tests pass.
- `cargo test -p laser-cli --test session`: seven real-pipe tests pass. Each
  request is answered before the next is written; transcripts print on failure.
- `npm run check`: passes, including tracked new files, caps, issue formatting,
  and LLP references. New Rust files remain below 1,500 lines.
- `cargo test --workspace --no-fail-fast`: all targets except `laser-sema --lib`
  pass. The failing tests are
  `tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser` and
  `tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects`.
  Both failed before this lane's changes: `trace.value` is present in
  `std/prelude.lsr` but absent from the sema builtin table. The local full-run
  transcript is `target/lane5-workspace-tests.log`.

[observed] Queries have regression coverage for canonical signatures with
leading comments/doc comments, a malformed declaration beside a valid one,
semantic invalidity beside a valid interface, a type query on a valid neighbor,
and capabilities with `provide`, `uses`, `main` parameters, and closure captures.
The code-page test scans quoted `E_`/`W_` literals in syntax, sema, Pilot, and CLI
source trees; it does not rely on a manually maintained emitted-code list.

## Session operation coverage

[observed] Every response carries `id`, loaded-source `revision`, and execution
`generation`. Malformed JSON/requests and unknown operations return errors;
request errors do not terminate the process. EOF ends it normally. Responses
flush immediately. The tests exercise:

| Operation | Verified behavior |
|---|---|
| `load` | Both `{path,text}` files and filesystem paths; diagnostics are nested diagnostic records |
| `eval` | Checked expressions/statements, loaded functions, fresh root tasks, copied values, effects, named results, pending evaluation, mutation/trap fencing |
| `test` | Isolated per-test results matching the wired `laser test` command; filters; the proposal's subscription test is actually executed |
| `trace` | Enable/disable returned trace records; runtime identity and revision accompany events |
| `clock` | Simulated advancement, deadline order, resuming parked tasks, cancellation drain, retirement |
| `fakes` | Two ordered successful responses and an error completion; installation does not deliver anything |
| `schedule` | Scripted policy; random reports `E_UNSUPPORTED` |
| `state` | Named results and parked task locals, dotted selectors, explicit depth/count/limits/truncation |
| `step` | A parked task remains parked without input; with scripted input it runs only until its next suspension/end |
| `retention` | Named roots, `*` census, pending-operation owners, no mutation during observation |
| `reset` | New generation, old identities refused, loaded code preserved, old operation buffers/tokens retained until retirement |

[observed] Tests load `examples/subscription/client.lsr` and `tests.lsr` and
exercise every operation on that loaded program. The fully passing lifecycle
scenario uses a direct scoped fetch/cancel expression; it does **not** establish
that the example's `observe` works. The latter was attempted and remains blocked.

## Retention evidence and proposal adaptation

[observed] The focused scoped-fetch scenario reaches both required points:

- After close and a scheduler turn, before completion: `pending_ops: 1`,
  `pending_retained: ["buffer", "token"]`, `orphan_cycles: 0`. The parked
  controlling root still owns its own lexical frames; these are separate from
  the fake's pending root set.
- After releasing the late completion and draining: a `retire` event,
  `pending_ops: 0`, `reachable: 0`, `orphan_cycles: 0` — the initial baseline.
- Reset while pending leaves the new world's reachable set empty and records
  one old `retirement_pending_ops` owner. A later explicit execution command
  releases it and emits `completed-after-reset` with the old generation.

[observed] The test reads and executes all thirteen requests from
`examples/subscription/retention.session.jsonl`, adapting the proposal in memory:
path strings in `files` become `paths`; `net.responses` becomes the `net` list;
clock starts at zero without a fake-clock declaration; omitted census root
becomes `*`; `task: "next"` becomes task 0; `trace.off` becomes `on: false`.
The source proposal is unchanged. Every response is inspected.

[observed] Expectations **not met** by the original subscription proposal:

1. `observe` first encountered `E_UNSUPPORTED: intrinsic clone`. A small,
   explicitly marked `LANE-STUB` in `session::checked_program` maps sema's
   builtin `Clone.clone` member to Pilot's existing `derive.clone` dispatch.
   Remove this adapter when lane 3 handles that resolution directly.
2. With that adapter, `observe` encounters `E_USE_AFTER_MOVE` at `watch` in
   `client.lsr` line 140: insertion passes the copyable object to an `own`
   parameter, and Pilot consumes its binding. This is inside the existing
   evaluator, outside this lane's ownership. The proposal's named test returns
   `trap` with that code. Its subscription pending/drain expectations therefore
   remain unproved. The regression accepts a future successful result, but
   currently verifies the exact known failure.
3. The proposal never creates root `last`; isolated `test` does not export its
   lexical locals. `state last` and `retention last` correctly return errors.
   Its subsequent step of task 0 also returns an error because isolated tests
   do not install their tasks in the retained session.
4. The proposal's old assertion that cancellation immediately makes
   `net.pending() == 0` also needs review against pass 2's detached-operation
   contract; cancellation alone is not retirement.

## Measurements

[observed] Command:

```
cargo test -p laser-cli --test budgets -- --ignored --nocapture
```

[observed] Mac Studio `Mac17,15`, Apple M5 Ultra, 36 cores (12 Super and
24 Performance), 256 GB RAM; arm64 macOS 27.0.1 (26A434); Rust 1.99.1,
workspace development/test profile (`opt-level = 1`). Node 26.11.1; Python 3.9.6.

| Measurement | Median | Sampling | Target |
|---|---:|---|---:|
| In-process `laser check examples/subscription` directory walk | 3.154 ms | 20 runs after 3 warmups | 1,000 ms |
| Positive subscription sources (`client.lsr`, `tests.lsr`) | 2.022 ms | 20 runs after 3 warmups | 1,000 ms |
| Warm session `40 + 2`, including serialized JSON response | 0.412 ms | 100 runs after 3 warmups | 100 ms |

[observed] The literal directory command currently includes
`examples/subscription/negative/`, so it reports expected negative-fixture
errors and duplicate mains and exits 1. The positive-source measurement checks
successfully. The directory number is a latency measurement, not evidence of a
successful package check. No subprocess is involved in either timing loop;
there is no new user-facing benchmark command.

## API additions and integration

[observed] `laser-pilot` exports `pub mod session`, with:

- `Session`: `new`, `world`, `generation`, `enter`, `start`, `evaluate`,
  `outcome`, `drive`, `step`, `clock`, `state`, `retention`, `reset`,
  `install_net`, `test_reports`, `clear_trace`, `trace`, and `effects`.
- `Completion::{Response, Error}` for queued fake responses.
- `checked_program` for construction plus the temporary Clone dispatch adapter.
- `observation` for a copied JSON value with explicit inspection metadata.

[observed] The underlying `World`, `Scheduler`, evaluator, AST, and sema table
shapes are unchanged. The CLI exports `session::Protocol::{new, handle_line}`
for in-process requests and measurement. Necessary wiring also edits CLI
`lib.rs`, `commands.rs`, `args.rs`, `output.rs`, and the old session-stub test.
The previously stubbed `laser test` now uses the same session test-result path.
The orchestrator should account for that overlap when integrating lane 4's
command work. No example helper was added and no external files were edited.

## Decisions and bounded limitations

[inferred] Choices not settled by the brief:

- An unfinished evaluation returns `status: pending` and a numeric task ID.
  A named pending root exposes its task-local bindings for inspection, without
  adding extra application roots; on completion the name holds the result.
- `caps` is the session's explicit fake capability binding. Expressions are
  checked in a synthetic test context, which permits async operations and the
  test intrinsics. Root accessor holes supply types only; they are removed
  from the executed block and replaced by actual World bindings.
- Scripts append in request order; completions are released only by execution
  operations, oldest pending operation first. A scripted step does not run a
  second task. Isolated tests get independent copies of the current script.
- Traps do not increment generation. Explicit reset does; replacing loaded
  sources also performs a reset to fence old execution identities. First load
  starts at generation zero. Optional request `generation` rejects stale IDs.
- Reset stores only independent old operation payloads and fenced tokens,
  never old frames or the application graph. The census reports these under
  `retirement_pending_ops`/`retirement_retained` separately from the new world.
- Result snapshots have depth 16, value budget 1,024, item budget 256, string
  prefix limit 4,096 bytes, and explicit truncation. Completed responses retain
  copied JSON only, not hidden live result roots. No pagination/cursor service
  is implemented; optional generation validation fences explicit execution IDs.
- Copyable named results can be used in later expressions. Reusing an owned
  result or a closure created by a previous eval reports `E_UNSUPPORTED`;
  loaded-source closures remain available. Their result roots remain available
  for copied inspection. Eval node IDs are distinct across requests.
- A drive operation has a 10,000-suspension-turn budget and can be continued
  with `step`. A non-suspending infinite loop still has the evaluator's existing
  limitation; this thin layer adds no preemption.
- Capability queries report directly recorded capability captures. Authority
  buried inside aggregate captures and resource/right bounds remains `unknown`.
  `effects` on eval lists the effects actually present in emitted effect records.
- The existing checker enforces pass 2's statement-position await restriction.
  This lane neither widens it nor restructures task storage or cancellation.

## Diagnostic codes

[observed] No new code was invented. New explanation pages cover the existing
`E_ASYNC_STALLED` and `E_DOMAIN_INVALID` codes. Protocol/session decisions use
`E_UNEXPECTED_TOKEN`, `E_UNSUPPORTED`, `E_DOMAIN_INVALID`, `E_OVERFLOW`,
`E_ASYNC_STALLED`, and `E_UNRESOLVED_NAME`. Checker/evaluator diagnostics retain
their original codes when forwarded. The source-enumerated set is:

`E_ACCESS_CONFLICT`, `E_AMBIENT_AUTHORITY`, `E_ARITY`, `E_ASSERT_FAILED`, `E_ASSIGN_IMMUTABLE`, `E_ASYNC_STALLED`, `E_AWAIT_OUTSIDE_ASYNC`, `E_BAD_ESCAPE`, `E_BAD_LITERAL`, `E_BREAK_OUTSIDE_LOOP`, `E_CANNOT_INFER`, `E_CAPABILITY_NOT_PROVIDED`, `E_CLOSURE_CAPTURES_VIEW`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`, `E_DUPLICATE_DEFINITION`, `E_EFFECT_NOT_DECLARED`, `E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_IMPLICIT_CONVERSION`, `E_INDEX_OUT_OF_RANGE`, `E_INVALID_TRY`, `E_ITER_INVALIDATED`, `E_LONE_SURROGATE`, `E_MISSING_BOUND`, `E_MISSING_FIELD`, `E_MOVE_OUT_OF_PLACE`, `E_NONEXHAUSTIVE_MATCH`, `E_NOT_CALLABLE`, `E_NO_METHOD`, `E_OBJECT_IN_FROZEN`, `E_OVERFLOW`, `E_PRIVATE_ITEM`, `E_PROFILE_NOT_FIRST`, `E_REGION_ESCAPE`, `E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`, `E_SHADOW_SAME_BLOCK`, `E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`, `E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_EOF`, `E_UNEXPECTED_TOKEN`, `E_UNKNOWN_FIELD`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`, `E_UNTERMINATED_STRING`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, `E_USE_AFTER_MOVE`, `E_VIEW_STORED`.
