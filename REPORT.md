# i3-cli delivery

[observed] Work started at `bc4c54c` on branch `i3-cli`. Read
`.lane/common.md`, `.lane/brief.md`, the governing RFC/plan, prelude, local
rules, and prior lane reports. `.lane/addendum-pass2.md` was absent at the
start and remains absent. No replacement addendum was invented and no
questions were asked. Repository changes are confined to `crates/laser-cli/`
and this requested report. No other crates, fixtures, examples, goldens,
branches, agents, or machines were changed or used.

## Delivered and verification

[observed] Commands run successfully against this delivery:

```sh
cargo fmt --package laser-cli
cargo build --workspace
cargo test -p laser-cli
npm run check
./target/debug/laser query interface examples/subscription/client.lsr:observe
./target/debug/laser check --stub-bodies examples/subscription/client.lsr
```

[observed] CLI tests: **88 passed, 0 failed**, with the existing manual
performance test ignored. The conformance runner, all explanation-page
inventory/source checks, and live session pipe tests pass. `npm run check`
passes budgets, 22 caps regressions, issue formatting, and LLP reference and
metadata validation. All Rust files remain below 1,500 lines; no dependencies
were added.

[observed] `query interface <file:item | id>` emits one JSON record with
seven named facets and an SHA-256 `summary_hash`. It includes canonical
source declarations and bounds, resolved record forms, checked effects,
explicit parameter modes, result `@name` access, callback retention,
capability parameters, explicit function-type authority bounds, and existing
ownership/resource obligations plus direct Result/Option result use. Item
IDs and locations are outside the hash; nested obligation spans are removed.
Hash input is the compact JSON of `facets`, with object keys sorted
recursively and no trailing newline. Tests recompute the hash, compare
replays, resolve an ID, preserve the hash under a body-only edit, and change
it under an authority-bound edit.

[observed] `query context` now carries `pure`, `purity_origin`, the same
`summary_hash`, `summary_status`, and `hash_use`. These fields remain in the
mandatory budget envelope. Existing context ID selection was factored into
`query_support` and is shared by the new queries. Read modes also appear in
human-readable dependency signatures. `query capabilities` includes public
item footprints, conservatively `unknown`, including records containing
unbounded callbacks through another record or collection.

[observed] `check --stub-bodies <file>` discovers the source package, clones
its AST, replaces external function bodies (including impl/trait/resource
members) with `todo`, and checks that AST afresh. It preserves declarations,
contracts, identities, module paths, source revision, spans, test blocks, and
the normal diagnostic/enforcement/summary formats. Both flag positions work.
The CLI completeness test compares all output records with a full package
check, normalizing only `elapsed_ms`, for **all six positive source files**:
subscription `client.lsr`/`tests.lsr`, key_encoder `codec.lsr`/`tests.lsr`, and
data_module `data.lsr`/`tests.lsr`. All match. A unit probe additionally compares
each retained file's diagnostics. Both collect every mismatch and name its
file. A synthetic package test proves external body errors disappear and a
local independent error remains; the implementation does not silently
recheck the original bodies.

[observed] `fmt` and `fmt --check` round-trip read modes, `@p`, function-type
`uses`, projections, and patches through the syntax printer. Formatting
collects mechanical `W_READ_REDUNDANT` proposals, validates/deduplicates their
edits, applies them in reverse byte order, reparses, and prints canonically.
Conflicting, out-of-range, cross-file, or unparseable proposals are refused;
other diagnostic rewrites are not applied. Tests supply actual Diagnostic /
Rewrite values for this path. The checker on this base does **not** yet
produce `W_READ_REDUNDANT`, so automatic removal on a real source file still
awaits that producer. No semantic claim is inferred from syntax alone.

[observed] Seven why pages contain failing/fixed Laser programs:
`E_READ_WRITE`, `E_READ_ESCAPE`, `W_READ_REDUNDANT`, `E_VIEW_ORIGIN`,
`E_CAPTURE_AUTHORITY`, `E_AMBIGUOUS_FROM`, `E_OBJECT_ACROSS_INSTANCE`.
All fourteen programs parse. The semantic producers are pending in the
checker lane, so these are not reported as executed semantic regressions.
Human diagnostic output uses core's ledger rendering once, removing the
previous duplicate suffix. The existing ledger-count assertion was updated
from 29 to 33 because syntax delivered D030–D033.

[observed] Session `step` replies include a `fault` record and `faults` array
on a runtime trap, even when tracing is disabled, while preserving request,
revision, execution generation, and trace information. Successful steps
collect existing `kind: fault` and `kind: instance, action: fault` events in
`faults`. A pipe test drives a suspended operation into an assertion trap.
`instance_trace` validates the instance ID and live generation, but returns
explicit `E_UNSUPPORTED` until Pilot exposes child traces. It never returns
the parent trace as child evidence, and the refusal leaves parent roots usable.

## Missing dependencies and every LANE-STUB

[observed] This base has the syntax additions but no checker summary,
purity, footprint, generated-source, or specialized stubbing API. Pilot has
no instance table/retained-child-trace API. Consequently the full lane is
**not feature-complete** across these absent dependencies. Exact remaining
markers, including pre-existing markers, are:

| Location | Current behavior | Integration action |
|---|---|---|
| `src/interface.rs`, `expand` (new) | Emits `E_UNSUPPORTED` and an explicit unknown query result with empty items. | Read sema's checked generated sources and emit one source record per generated item for projections, patches, From derivations, and trait adapters. A synthetic `Trait.of` item selector also needs that generated-item lookup. |
| `src/interface.rs`, `facets` (new) | Partial adapter over existing AST/Tables facts. `creates_managed_storage` is unknown; restriction and foreign sets are empty. `summary_status: partial`, `hash_use: presentation`. | Replace with the checker seven-facet summary. Include transitive declaration dependencies, generated items, managed-storage creation, inferred receiver modes, and full nested obligations. Keep unknown facts explicit. |
| `src/interface.rs`, `footprint` (new) | All footprints are conservatively unknown, including explicitly bounded callbacks. | Read `Tables.footprints`; do not treat an omitted bound as empty. |
| `src/interface.rs`, `pure` (new) | Always false with `purity_origin: unknown`. This is absence of proof, not a proved impurity fact. | Read `Tables.purity` and update the adapter-specific test expectations. |
| `src/stub_bodies.rs`, `check` (new) | Working AST substitution and fresh path-aware checker call. Both completeness tests pass. | Replace with sema's specialized entry if provided, preserving probe independence and diagnostic output. |
| `src/session.rs`, `instance_trace` (new) | Valid request returns `E_UNSUPPORTED`; malformed ID and stale generation are distinguished. | Call Pilot's retained child-trace API; retain generation checks and child identity. |
| `tests/session.rs`, instance trace test (new) | Tests explicit refusal and parent-state preservation. | Replace refusal assertions with spawn/fault/restart/child-trace assertions once Pilot lands. |
| `src/backend.rs`, panic adapter (pre-existing) | Only legacy lane-todo panics become unsupported errors. Other panics propagate. | Remove after confirming no upstream entry points need it. |
| `src/commands.rs`, returned Err rendering (pre-existing) | Uses the root trace value snapshot because RunReport has no returned-error value. | Prefer an explicit Pilot returned-error API if provided. |
| `src/nodes.rs`, RecordUpdate (pre-existing) | Does not enumerate record-update children for positional type queries. | Traverse base and field expressions. The new composition type forms are enumerated. |
| `src/session_names.rs`, RecordUpdate (pre-existing) | Does not discover free roots inside record updates. | Traverse base and field expressions. |
| `src/session.rs`, `deliver_net` (pre-existing) | Holds unused completions and feeds pending operations. | Replace with Pilot's complete script-replacement API. |
| `src/session_fakes.rs`, installation (pre-existing) | Refuses unsupported new fake script fields atomically. | Connect the new Pilot fake installation APIs. |
| `src/session_fakes.rs`, retention spelling (pre-existing) | Adapts orphan_cycles to unreachable_cycles. | Remove when Pilot publishes the desired spelling directly. |

[observed] The partial summary and conservative purity/footprint tests
intentionally describe this checkout's adapters. Update those assertions when
connecting real checker facts. Passing the current six-file completeness
probe does not prove the pending composition semantics complete, nor authorize
using the partial hash for caching. Corpus changes remain the corpus lane's
work; no conformance oracle was re-blessed.

## Decisions in gaps

[inferred] These choices are local CLI/protocol details, not new language rules:

- Reuse context's package-local ID and `file:name` selector behavior for the
  new queries, including resource declaration/implementation deduplication.
  Interface diagnostics are embedded in its single record; valid neighbors
  remain inspectable when the package has an invalid item.
- Expose seven facets under `facets`; hash only that canonical object with
  core's SHA-256 and retain the usual `sha256:` prefix. Publish explicit
  partial/presentation markers until the checker supplies all facts.
- Stubbing a file checks its package, excluding conventional negative-fixture
  directories and nested packages, matching existing query discovery.
  Completeness compares full package output against each stubbed file;
  `elapsed_ms` is the only ignored field. Negative fixtures are separate
  programs and are not part of the six positive package files.
- Keep the formatter useful on incomplete source: semantic diagnostics do not
  block ordinary formatting, and only a positive mechanical redundant-read
  proposal permits removing `read`. No public read-self proposal is silently
  accepted by the formatter.
- Spell the child query `{"op":"instance_trace","instance":<nonnegative integer>}`
  with the existing request ID/generation envelope. A step trap returns
  `kind: step, ok: false, code, message, fault, faults`; the nested fault carries
  task, revision, generation, code, and message. Child fault events remain
  unchanged in the step's trace/faults list when Pilot supplies them.

## Diagnostics and shared interfaces

[observed] **No new diagnostic codes were invented.** Newly added explicit
producers reuse `E_UNSUPPORTED` (unavailable expansion/child trace),
`E_UNEXPECTED_TOKEN` (malformed child-trace request), and `E_DOMAIN_INVALID`
(stale live generation). Step faults forward the original Pilot trap code.
The formatter consumes `W_READ_REDUNDANT`; it does not emit that warning.
The seven new pages anticipate codes owned by sema/Pilot.

[observed] Across the CLI's existing explicit producers, codes are
`E_IDENTITY_DUPLICATE`, `E_UNSUPPORTED_TARGET`, `E_UNSUPPORTED`,
`E_UNEXPECTED_TOKEN`, `E_DOMAIN_INVALID`, `E_UNRESOLVED_NAME`, and
`E_TYPE_MISMATCH`. Existing usage errors remain `kind: error` without an
invented diagnostic code. Parser/checker/Pilot diagnostics and trap codes are
forwarded unchanged; the complete embedded explanation inventory follows.

`E_ACCESS_CONFLICT`, `E_AMBIENT_AUTHORITY`, `E_AMBIGUOUS_FROM`, `E_ANNOTATION_DISAGREES`, `E_ARITY`, `E_ASSERT_FAILED`, `E_ASSIGN_IMMUTABLE`, `E_ASYNC_STALLED`, `E_AWAIT_OUTSIDE_ASYNC`, `E_BAD_ESCAPE`, `E_BAD_LITERAL`, `E_BREAK_OUTSIDE_LOOP`, `E_CANNOT_INFER`, `E_CAPABILITY_NOT_PROVIDED`, `E_CAPTURE_AUTHORITY`, `E_CLOSURE_CAPTURES_VIEW`, `E_CONTRACT`, `E_CONVERSION_FAILED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`, `E_DOMAIN_INVALIDATED`, `E_DUPLICATE_DEFINITION`, `E_EFFECT_NOT_DECLARED`, `E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_IDENTITY_DUPLICATE`, `E_IMPLICIT_CONVERSION`, `E_INDEX_OUT_OF_RANGE`, `E_INFERENCE_BUDGET`, `E_INOUT_OVERLAP`, `E_INTRINSIC_OUTSIDE_PRELUDE`, `E_INVALID_TRY`, `E_ITER_INVALIDATED`, `E_KEY_NOT_FOUND`, `E_LONE_SURROGATE`, `E_MISSING_BOUND`, `E_MISSING_FIELD`, `E_MOVE_OUT_OF_PLACE`, `E_NONEXHAUSTIVE_MATCH`, `E_NOT_CALLABLE`, `E_NO_METHOD`, `E_OBJECT_ACROSS_INSTANCE`, `E_OBJECT_IN_FROZEN`, `E_OVERFLOW`, `E_PRIVATE_ITEM`, `E_PROFILE_NOT_FIRST`, `E_PROFILE_REQUIREMENT`, `E_READ_ESCAPE`, `E_READ_WRITE`, `E_REFINEMENT`, `E_REFINEMENT_FAILED`, `E_REGION_ESCAPE`, `E_RESOURCE_IN_OBJECT`, `E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`, `E_RESULT_DISCARDED`, `E_SHADOW_SAME_BLOCK`, `E_STACK_OVERFLOW`, `E_TEST_NONDET_UNDECLARED`, `E_TYPE_MISMATCH`, `E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_EOF`, `E_UNEXPECTED_TOKEN`, `E_UNKNOWN_FIELD`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`, `E_UNTERMINATED_STRING`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, `E_USE_AFTER_MOVE`, `E_VIEW_ACROSS_AWAIT`, `E_VIEW_ORIGIN`, `E_VIEW_STORED`, `N_INCOMPLETE`, `W_CONTRACT_ASSERTED_NOT_PROVED`, `W_READ_REDUNDANT`.

[observed] Shared interfaces changed: **none** in `laser-core`, `ast.rs`,
`tables.rs`, `types.rs`, or `std/prelude.lsr`. No public Rust CLI entry point
was added. Changes to command variants and query helpers are crate-private;
the new query/session JSON fields are described above.

[observed] Integration can take implementation commit `78f3b52`, followed by
the final test/report commit. Connect the checker/Pilot adapters listed above,
then rerun the two completeness tests, the CLI crate suite, and the repository
gate with those lanes integrated. No merge or push was performed here.
