# Lane 3 — Pilot runtime

[observed] Implemented in `crates/laser-pilot/src/`, with the prelude adjustments
explicitly requested by the lane brief and declarations for both trace intrinsics.
No dependency, AST, semantic-table, CLI, checker, or parser files changed. All
implementation and Git writes stayed inside this worktree.

## What works and the evidence

[observed] The runtime now includes:

- A tree-walking evaluator for functions, inherent methods, records in all three
  forms, enums, constructors and imported variant aliases, patterns and guards,
  closures, lists, ordered maps and sets, templates, ranges, labelled loops,
  assignment places, `inout`, `own`, `?`, `using`, regions, lexical `provide`,
  async functions/blocks, and `await`.
- Dispatch for all 122 intrinsic names now in `std/prelude.lsr`. Collection
  callbacks use the evaluator. Structural helpers cover equality, ordering,
  clone, debug/display, default construction, and deterministic hashing.
  Float equality follows IEEE semantics; ordinary float ordering is rejected
  by the collection comparator. `total_cmp` is explicit.
- Checked arithmetic for all ten `IntKind`s, including exact i53/size bounds,
  zero division, shifts, and wrapping/saturating/checked alternatives.
- An arena with generation-bearing references, object identity, structural
  frozen equality, captured environments, futures, task resources, and local
  cells. Retention walks are bounded. The census removes zero-reference slots
  to a fixpoint and counts cyclic strongly connected components in the remainder.
  Its orphan-object list also includes objects retained downstream of cycles.
- One task thread at a time receiving the owned `World` over channels. Threads
  use 256 MiB stacks; the default 10,000-call limit is exercised by a test.
  Scheduler steps, response release order, timers, cancellation at suspension
  points, ordered scope drain, and late completion retirement are deterministic.
- Dynamic shared-read and iteration reservations, including direct closure
  calls. Writes fail before touching a reserved collection. Both enforcement
  records begin each World trace.
- Custom resource cleanup on orderly exits, including `return`/`?`; exactly-once
  logical close; `Err(Closed)` through closed handles. Fatal unwinding does not
  execute arbitrary Laser cleanup in damaged state.
- Fresh fake clocks, network queues, and consoles; host console output and real
  clock support; the specified deterministic unsupported-host-network error.
  Effect arguments are length/digest observations of payloads, including frozen
  requests. Effects identify host versus fake capabilities.
- Task/region/resource/effect/value/error/trap/domain/notify/retire/promote and
  retention events, with task and sequence on every record. Notifications redact
  their payload. Ordinary intermediate expressions are not value-traced.
- Separate test fixtures, failure/incomplete/trap reporting, trap-domain refusal,
  and bounded copied state inspection.

[observed] Verification commands:

```sh
cargo fmt -p laser-pilot --check
cargo build
cargo build --workspace
cargo test -p laser-pilot
cargo test --workspace
PATH="$PWD/.lane/bin:$PATH" npm run check
```

[observed] Pilot has **34 passing tests**. The workspace adds five core tests;
syntax, sema, and CLI are still scaffolds in this checkout. The repository gate
passes all budget, caps regression, issue, and LLP checks. Every Pilot Rust file
is below 1,500 lines; the largest is the evaluator fixture module, about 1,040
lines. A non-gating Clippy run completed with style suggestions; ordinary builds
have no warnings.

[observed] Fixtures include two-task interleaving, scripted fetch and timer
completion, cancellation after a response is ready but before delivery, scope
exit order, late retirement, closed handles, callback mutation through aliases,
iteration invalidation, a real AST closure/object orphan cycle and its edge
break, unjoined task-result retention, complete trace replay, listener A closing
B, a no-op mutator distinguished by explicit observation, and a seeded wrong
listener rejected by an assertion. Tests also prove that checked moves,
captures, cleanup lists, signature modes, intrinsic resolution, nominal
`Response` identity, and imported variant resolution are consumed from Tables.

[observed] An informal local benchmark in `.lane/bench.rs` evaluated `40 + 2`
10,000 times in an already-running evaluator after 100 warmups: **0.059 µs per
evaluation** on this machine's dev build. This excludes parsing, thread startup,
and protocol transport; it is not a CLI latency or subscription benchmark.
Rebuild the local harness with the `rustc --extern` paths to the four workspace
rlibs and run `.lane/bench`. No timing assertion was added to the test suite.

## Public interfaces and integration

[observed] The original `run_main(files, tables, diags) -> RunReport` signature
and its `trace`, `status`, and `stdout` fields remain intact. Added:

```rust
run_tests(files: &[File], tables: &Tables, filter: Option<&str>) -> Vec<TestReport>
// TestReport: name, status, message: Option<String>, span: Option<Span>, trace
// status: passed | failed | incomplete | trap

World::new(domain, test_mode)
World::new_generation(domain, test_mode, generation)
World::state(&self, path: &str) -> Json
World::retention(&self, root: &Value) -> Json
World::census(&self) -> Json

Scheduler::new(world)
Scheduler::spawn_root(body) -> RuntimeResult<TaskId>
Scheduler::step(task) -> RuntimeResult<bool>
Scheduler::run_until_idle() -> RuntimeResult<()>
Scheduler::world() / world_mut()
Scheduler::result(task)
Scheduler::into_world()
```

[observed] `eval::program::Program` indexes files and checked tables;
`eval::Evaluator` exposes expression, block, function, and future entry points
for the session lane. `TaskContext` implements the baton exchanges. Keep a
Scheduler alive to resume parked tasks: `into_world()` shuts its worker threads
down and is for final handoff/retirement, not pausing. Named session roots go in
`World::roots`. Inspection creates no application roots and advances nothing.
A reset controller should create a new generation and retain old operation
owners for retirement; this lane does not implement the JSON session protocol.

[observed] Standard enum identities (`Option`, `Result`, cancellation/errors,
and ordering) use reserved runtime DefIds in `value.rs`. Nominal prelude records
such as `Response` use the checker's IDs when present. Do not index `Tables.defs`
with a reserved runtime enum ID; `value::enum_name` describes those enums.
Runtime site spans use file IDs and byte offsets. The CLI should render them
through its SourceMap and add the source revision to command/session responses.

[observed] Prelude changes that lane 2 must mirror:

1. `yield_now() -> Future<Result<(), Cancelled>>`.
2. `Clock.sleep(...) -> Future<Result<(), Cancelled>>`.
3. `trace_notify(listener: i53, payload: string)`, intrinsic `trace.notify`.
4. `trace_value<T>(value: T)`, intrinsic `trace.value`, for explicit observations.

## Missing, fallback, and limited behavior

[observed] The parser/checker still contain their original `todo!()` bodies;
`cargo test -p laser-syntax` reports zero tests. Consequently, this lane proves
execution through hand-built ASTs and Tables, not source parsing or the complete
`examples/subscription` command. No other lane's stub was replaced.

[observed] Two fallbacks are explicitly marked `LANE-STUB`:

- `eval/capture.rs` walks free AST names when `ClosureInfo` is absent. It copies
  copyable captures and moves other captures. Complete capture facts take
  precedence; view escape and view-across-await legality remain sema's work.
- `eval/program.rs` supplies Request/Response record metadata while the builtin
  table is absent. Checked metadata takes precedence.

[observed] Additional scaffold accommodations: absent declaration IDs receive
stable parse-local synthetic IDs; absent literal types default to i53; missing
record forms and signature information come from the AST; unresolved builtin
method spellings have a runtime fallback. Remove or tighten these accommodations
when enforcing a fully checked closure after integration. Generic validation,
trait eligibility, containment, static move rejection, region escape, and
resource accountability are trusted checker obligations.

[observed] Borrowed parameters retain their actual places and reservations, but
some evaluator reads still clone Rust payload snapshots internally. This is
observable-semantics evidence, not evidence for the spec's zero-copy cost claim.
Region bytes are an estimate, not native allocation measurement; provenance for
`promote` comes from `Ty::Region`, and is explicitly null when unavailable.

[observed] Completion fencing tracks task and scope resources. A subscription's
close body must close/cancel its associated child task; the runtime does not
infer arbitrary application registration ownership. Listener filtering is
application logic and is exercised by the listener-order fixture.

[observed] Host network support, additional capabilities, user trait
implementations, unsafe execution, and the full session/reset controller were
not added. Unsupported runtime constructs report `E_UNSUPPORTED`. A run/test
with only parked tasks and no supplied completion reports `E_ASYNC_STALLED`;
the library scheduler itself can remain idle for the next explicit session
operation.

## Diagnostics

[observed] Every emitted code:

`E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_ASYNC_STALLED`,
`E_CAPABILITY_NOT_PROVIDED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`,
`E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_INDEX_OUT_OF_RANGE`,
`E_ITER_INVALIDATED`, `E_NONEXHAUSTIVE_MATCH`, `E_OVERFLOW`,
`E_REGION_ESCAPE`, `E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`, `E_UNREACHABLE`,
`E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`,
`E_USE_AFTER_MOVE`.

[inferred] New runtime-specific codes requiring CLI `why` entries are
`E_ASYNC_STALLED` (no runnable task/completion) and `E_DOMAIN_INVALID` (entry
into a trapped generation). The other codes come from the plan, language,
prelude, or lane brief. Cancellation and closure are ordinary enum errors,
not new diagnostic codes.

## Choices where the brief did not settle representation

[inferred] These are implementation decisions, not human-ratified language changes:

- i53 wrapping uses modulo the cardinality of its symmetric range, `2^54 - 1`;
  size wrapping uses `2^53`. Shift-count widths are 54 and 53 respectively;
  every resulting integer is still range checked.
- `Default` on a derivable enum selects the first variant and defaults its
  members. Recursive defaults require an explicit implementation.
- Derived hashing uses the first eight SHA-256 bytes of deterministic structural
  JSON, interpreted little-endian. Nested object handles keep identity; frozen
  payloads hash structurally. Clone retains nested handle identity.
- Fake requests/completions are retained as observable fake state. They are
  included in census roots while observable. Inspection is bounded to depth
  16, 1,024 visited nodes, and 256 entries per container, with truncation explicit.
- Console print appends exactly its string, without an implicit newline.
  String splitting and trimming use Rust's Unicode-aware standard operations.
- An assertion produces a trap event and invalidates its fixture, while its
  TestReport status is `failed`. A reached hole is `incomplete` and does not
  invalidate otherwise intact state.

[observed] Orientation used LLP 0007's architecture and scope, LLP 0001.002
sections 5–11 and 15, and LLP 0001.003 sections 3–3.2. They are in `current/`;
foundation remains empty. No additional process or design document was created.
The remaining handoff is integration with lanes 1, 2, and 4, not a request for
new process apparatus.

## Git handoff — sandbox constraint

[observed] The ordinary first commit failed because the linked worktree index
lives at `/Users/ccheever/projects/laser/.git/worktrees/lane3/index.lock`, outside
the writable sandbox. The shared `lane3-pilot` branch therefore still points at
the original base. No shared Git metadata was changed.

[observed] Real commits were instead created in `.lane/git`, with this same
worktree and base commit `650d882d12720b124fb7ed4b71660bd661a2ac90`. The final
commit includes this report. `.lane/lane3-pilot.bundle` exports the commit chain
and `.lane/final-commit.txt` names its tip. The orchestrator can import it with:

```sh
git fetch /Users/ccheever/projects/laser-lanes/lane3/.lane/lane3-pilot.bundle lane3-pilot
git cherry-pick 650d882d12720b124fb7ed4b71660bd661a2ac90..FETCH_HEAD
```

[observed] For local verification, `.lane/bin/git` selects `.lane/git` only when
running in this worktree. This lets `npm run check` see staged new files without
interfering with the caps tests' throwaway repositories. The wrapper and local
Git metadata are untracked handoff artifacts; repository check scripts and Git
configuration outside this worktree were not modified.
