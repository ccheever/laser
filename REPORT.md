# i3-pilot report

[observed] This lane changes only `crates/laser-pilot/` and this report.
`.lane/common.md` and `.lane/brief.md` were read in order. The requested
`.lane/addendum-pass2.md` is absent. No agents were spawned, branches changed,
repositories cloned, or code outside this worktree edited. No dependency was
added. The initial implementation is committed as `18e7cdd`; its first edge-case
and broker-copy pass is `a77723e`. The final commit contains this report and the
remaining runtime fixes.

## Governing context

[observed] Foundation is empty; the root and current specifications remain
Draft. The implemented scope follows LLP 0007's Third iteration, P26–P30,
and the revised rules of LLP 0001.019 §§1–5, including the panel disposition.
The former header-counter read design and same-loop child design were not
implemented. `llp-orient` and `style` were read and applied. Shared contracts
in `laser-core`, `laser-syntax/src/ast.rs`, `laser-sema/src/{tables,types}.rs`,
and `std/prelude.lsr` were not edited.

## Verification

[observed] These checks pass:

- `cargo build --workspace`.
- `cargo test -p laser-pilot`: **142 passed**, including the prelude intrinsic
  dispatch agreement test, composition regressions, patch codec regressions,
  and copied-message boundary tests.
- `cargo fmt -p laser-pilot -- --check` and `git diff --check`.
- `npm run check`: budgets, all 22 caps regressions, issue formatting, and LLP
  references/metadata.
- `./target/debug/laser test examples/key_encoder`: **4 passed**.
- `./target/debug/laser test examples/data_module`: **6 passed**.
- Subscription's positive package through `laser test`: **15 passed**. As
  documented in `examples/subscription/README.md`, copy `package.json`,
  `client.lsr`, and `tests.lsr` into an isolated directory before running this
  command. Verification used a temporary directory inside `.lane/`, removed
  afterwards. The existing CLI oracle integration test also passes:
  `cargo test -p laser-cli --test cli oracle_suites_pass_and_subscription_pins_pending_and_drained_retention`.

[observed] `laser test examples/subscription` intentionally includes negative
sources. It exits 1 with 16 passed, 3 failed, and 22 diagnostics; it is not the
positive-package check. Passing multiple file paths to `laser test` is also
not a substitute: this CLI invocation can report zero tests.

[observed] `cargo test --workspace --no-fail-fast --quiet` reports all three
remaining failing targets; all other targets pass:

1. CLI `why::every_code_literal_in_compiler_sources_has_a_page`: the CLI lane
   must add the **E_OBJECT_ACROSS_INSTANCE** page for its new runtime uses.
2. CLI `iteration2::rust_spelling_fixtures_name_the_versioned_divergence_ledger`:
   the syntax/corpus update has 33 divergences, while the older assertion
   expects 29. No divergence ledger or CLI test was edited here.
3. Sema's two prelude agreement tests: its builtin table has not yet absorbed
   the new prelude signatures. The checker lane owns this update.

## Runtime behavior delivered

[observed] Read parameters establish call-scoped read provenance. Following an
object handle through that provenance acquires a whole-object shared reservation
on first touch, deduplicated per scope. Nested scopes acquire independent loans;
the outer loan survives inner return. Exclusive reservations prevent acquisition,
and writes through aliases, reentrant callbacks, or cloned nested handles fail
before mutation. Objects not yet reached remain writable. Read scopes also end
when their awaited async function finishes. Existing checked function signatures
still take precedence over AST parameter modes.

[observed] A runtime view holds its backing `Place` and range. Its independent
reservation survives ordinary call-loan cleanup. Result access mode is fixed
before function-block cleanup/return delivery; regressions exercise both writes
and reads attempted by return-time cleanup callbacks. A caller can write through
a mutable result view, while aliases are fenced until its last use. The old
unsupported local-view regression now verifies a real borrowed binding. View
indexing, methods, and iteration execute against the backing value.

[observed] Every new buffer intrinsic executes: `bytes.view`,
`Slice.new/view/sub/len/start/to_bytes`, and
`Cursor.new/take/peek/remaining/position`. Slice subranges retain immutable backing
and validate bounds; compact copying is explicit. Cursor take advances and
reserves exclusively, but its `[]u8` result remains read-only as declared.
Immutable byte views require no runtime reservation. Bounds fail before cursor
state advances.

[observed] Projection records, renames, nested projections, patch records and
`apply`, derived enum `From`, and eligible `Trait.of` records are synthesized
from declaration field lists, then execute through ordinary function/closure
invocation. Trait methods share their captured receiver, retain declared provided
authority outside the construction scope, and forward `inout`/`own`/`read`
parameter modes. Derived `From` participates in synchronous and asynchronous `?`.
The typed JSON walker distinguishes omitted patch fields (`Unchanged`), explicit
null for optional fields (`Set(None)`), and supplied values. Encoding is
symmetric, and unknown, duplicate, missing-required, or wrongly typed members
remain shape errors. Ordinary nonpatch Option encoding retains its existing
mapping.

[observed] `Instance.spawn` starts a separate OS thread with a separate World,
heap, scheduler, trace, and rebuilt capability adapters. A synchronous channel
exchange keeps the parent parked during each child call. Requests, replies, and
adapter protocol values are deep-copied, including frozen payloads, strings,
bytes, nested collections, and dynamic JSON source tokens. Defensive boundary
checks reject objects, views, resources, functions, and capabilities inside
messages. The supplied Caps record instead carries validated broker adapter IDs.

[observed] On a child trap the broker fences/retires pending operations, lists
outstanding RecoveryIds as abandoned, and drops the child World. No Laser
resource-close body runs in the damaged child. Later calls return `Fault.Closed`;
restart creates a fresh heap and reruns init, while external adapter state
persists. Close also retires operations and records abandonment. The falsifier
checks state mutation, an unresolved write, a pending read, original fault
propagation, absence of application cleanup, unchanged parent object allocation,
Closed fencing, and working state after restart. Separate regressions verify
shared fake scripts/files and copied message backing.

## Integration stubs and remaining limits

[observed] The checker lane's new Tables are not present on this base. The
following `LANE-STUB` sites make the handoff explicit:

- `eval/access.rs::read_binding_scopes`: conservative AST propagation from read
  inputs; replace with per-expression read provenance. A fresh result computed
  using a read input can currently inherit extra read restrictions.
- `eval/access.rs::result_view`: resolve result origin/access from checker facts
  instead of the source `At` annotation. Origin legality itself is the checker's
  responsibility; this lane does not introduce a second static checker.
- `eval/access.rs::release_dead_views`: AST suffix liveness retains outer
  bindings conservatively across nested blocks/loops; switch to the checker's
  exact last-use facts. Call/result reservations already have separate ownership.
- `eval/call.rs`: generated wrapper parameter modes are available locally;
  ordinary typed closure modes need the checker's callable facts.
- `eval/contracts.rs`: `?` currently finds its target from the function's
  declared Result and selects a generated conversion using checked source types
  when present. Replace with per-try resolved From facts, especially for fully
  generic specializations and returned/anonymous function bodies.
- `eval/generated.rs`: consume generated checked AST bodies/identities when
  exported. Current fallback synthesizes ordinary AST with synthetic identities
  and uses the actual checked record identity where available. Synthetic
  Trait.Fns names are per receiver implementation; reconcile with the checker's
  generated record identities.
- `eval/composition_tests.rs`: new-language fixtures deliberately run with empty
  Tables until checker acceptance lands. These verify runtime behavior, not
  static diagnostic acceptance or effect/authority inference.
- `eval/schema_patch_tests.rs`: supplies the generated Patch<F> field types and
  patch marker manually while testing the actual typed walker. Replace the
  fixture setup with a checked patch declaration after the sema merge.
- `instances.rs::abandon`: the supplied prelude has a synchronous `Dir.read`.
  There is no pending fake filesystem-read operation to retire. The falsifier
  uses a pending fake HTTP read instead; synchronous fake filesystem sharing is
  tested separately. An asynchronous filesystem falsifier requires its owner's
  contract change, which this lane was forbidden to make.

[observed] No scoped aggregates, native subprocess, native emitter, Sunfish key,
Rust shim, or new source-language syntax was added. Fully checked end-to-end
execution of the new forms requires the checker handoff above. New generated
bodies do not fabricate checker authority, purity, recoverability, or summary
facts.

## Decisions in implementation gaps

[inferred] Per-scope BTreeMaps provide deterministic first-touch deduplication
and acquisition counts. Reservations cover the touched object or lent backing
place; they do not promise consistency for unread objects or disjoint dynamic
subranges. Pilot's existing value reads can materialize interpreter snapshots;
the lent representation itself retains the owner/range rather than a copied
buffer. This is not a native allocation/copy-performance measurement.

[inferred] The parent holds its World while waiting for the child channel;
other parent tasks do not interleave with that child call. Fake adapter scripts
are handed over and merged in this fixed order. Parent pending-operation IDs
remain in the parent scheduler and child pending IDs stay in the child. Host
adapters are rebuilt from their descriptors; this implementation adds no new
host I/O implementation. A child call that has no runnable completion or queued
response faults with existing `E_ASYNC_STALLED` rather than waiting for an
unavailable parent-driven fake completion.

[inferred] Child state is rooted by an internal Place, and each restart has an
incarnation number. RecoveryIds include child domain, incarnation, and operation
ID, avoiding collisions with parent operations or previous child heaps. A child
initialization trap returns `Err(Fault.Trapped)` without producing an Instance
resource; restarting an open healthy instance first abandons its old World.

[inferred] Eligible trait function records share one owned receiver cell across
all method closures. Their provided capabilities are captured from the impl's
checked uses list, or its declared list in the fallback. This preserves runtime
access to that authority; declaration footprint validation remains the checker's
job. Generated conversion dispatch uses nominal identity plus concrete argument
type keys, with runtime fallback for deliberately unchecked fixtures.

## Trace and Pilot interfaces

[observed] New parent records retain existing `kind/task/seq` fields:

- `reservation`: `action: "acquire"`, `mode: "read"`, `scope`, `owner`, and
  cumulative per-scope `acquisitions` for successful first touches.
- `reservation`: `action: "acquire"`, `mode: "view" | "exclusive"`, `owner`,
  and `loan` for mutable-backing result/local views.
- `instance`: `id` and `action: "spawn" | "call" | "fault" | "restart" | "close"`.

[observed] Child records are kept separately in
`World.instance_traces: BTreeMap<u64, Vec<Json>>`; the session exposes
`Session::instance_trace(id) -> Vec<Json>`. Records additionally carry
`instance_domain` and `incarnation`. Each incarnation's `seq` values are retained
once, including on normal close. Abandonment is an `obligation` record with
`action: "abandoned"` and `recovery_id`; existing `retire` records describe
pending-operation retirement. Abandoned obligations are never reported as
resolved, transferred, accepted, or discharged.

[observed] Internal Pilot interface additions include `Place.read_scopes`,
`Value::View`/`Value::Slice`, builtin Slice/Cursor/Instance/Fault identities,
`FutureKind::InstanceCall`, the async function read-scope field, Program generated
item/capture/conversion maps, and World read/view/instance ownership state.
No shared `laser-core`, AST, sema Tables/types, or prelude interface was changed.
The CLI owner must expose the separate child trace through its session protocol
if required; this lane only owns the Pilot accessor.

## Runtime diagnostic inventory

[observed] **E_OBJECT_ACROSS_INSTANCE** is newly emitted at defensive runtime
boundaries and is already named by P30. **E_ACCESS_CONFLICT** is reused for read
and result-view reservations. No diagnostic spelling outside P26–P30 was added.
Fault variants, abandoned RecoveryIds, and JSON shape errors are values rather
than additional diagnostic codes.

[observed] Full runtime code inventory: E_ACCESS_CONFLICT, E_ASSERT_FAILED,
E_ASYNC_STALLED, E_CAPABILITY_NOT_PROVIDED, E_CONTRACT, E_DIVIDE_BY_ZERO,
E_DOMAIN_INVALID, E_FORGED_CAPABILITY, E_HOLE_REACHED, E_INDEX_OUT_OF_RANGE,
E_ITER_INVALIDATED, E_NONEXHAUSTIVE_MATCH, E_OBJECT_ACROSS_INSTANCE, E_OVERFLOW,
E_REFINEMENT, E_REGION_ESCAPE, E_RESOURCE_UNCLOSED, E_STACK_OVERFLOW,
E_TYPE_MISMATCH, E_UNREACHABLE, E_UNRESOLVED_NAME, E_UNSUPPORTED, E_UNWRAP_ERR,
E_UNWRAP_NONE, E_USE_AFTER_MOVE.
