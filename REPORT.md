# i2-pilot runtime amendment report

[observed] Work is confined to `crates/laser-pilot/` and this report. The supplied
`.lane/common.md` and `.lane/brief.md` were read in order. The requested
`.lane/addendum-pass2.md` does not exist in this checkout. Work resumed from the
orchestrator's interruption snapshot `c3dcff8`, after implementation commit
`6b0ffcc`.

## Verification

[observed] The following commands pass on this lane:

- `cargo fmt -p laser-pilot -- --check`
- `cargo build --workspace`
- `cargo test -p laser-pilot`: 105 tests; includes
  `every_prelude_intrinsic_has_a_dispatch_path` against the rewritten prelude.
- `./target/debug/laser run .lane/smoke-first.lsr`: status `ok`; its console
  observation is `sum=5 total=12 pick=8\n`.
- `./target/debug/laser test examples/key_encoder`: 4 passed, 0 failed.
- `npm run check`: caps, 22 caps regression tests, issue format, and LLP references.
- `git diff --check`.

[observed] A supplemental `cargo fmt --all -- --check` fails on existing
formatting in `crates/laser-core/`, which has no lane changes relative to
`cda97df`. Pilot's scoped formatting check passes; other lanes' files were
left untouched.

[observed] `./target/debug/laser test examples/subscription` still fails:
4 passed, 8 failed, 21 errors. The runtime reports `E_UNSUPPORTED: intrinsic
net.fetch`. This is the migration dependency anticipated in the brief; the
corpus/example owner must replace whole-request `fetch` calls with
`https_origin(...).unwrap().get(...)`. No golden files were rewritten here.

## Delivered behavior

[observed] Unreachable cycles remain census observations and no longer fail
runs or session tests. Census keys are `unreachable_cycles` and
`unreachable_cycle_objects`; the latter still includes downstream garbage
retained by the comparison reference-counting model. Existing fields remain,
and `root_sets.unresolved` identifies pending obligations. The arena still
keeps slots for census accounting during a run; this change is the requested
logical garbage/retention behavior, not a native collector implementation.

[observed] HTTP clients validate and retain an HTTPS origin. Requests record
method, origin, path, and body. Reads return Response/NetError; writes return
Receipt/OpError. Lost acknowledgements and cancellation after submission
produce one Unresolved owner per operation; pre-submission cancellation makes
no request. Late completions retire the operation buffer and token without
re-delivering. A reply whose commitment is already known remains a receipt if
cancellation happens before delivery. Resolution parks until scripted and
answers follow wait registration order, not task identity. Resolver queues
resolve in transfer order. Closing an unresolved owner, closing a nonempty
resolver, abandoning an obligation at block exit, or ending a run with an
outstanding obligation traps `E_RESOURCE_UNCLOSED`. Cancelling a resolution
returns `Err(the same owner)`. Transfer and acceptance emit effect records;
failed transfer also emits a record and preserves accountability.

[observed] New capabilities implement seeded SplitMix64 and OS randomness,
scripted/process environments, a fake filesystem and anchored host directories,
read-only narrowing, timers, scope drain, deadline cancellation, and waiting for
scope cancellation. Regressions cover host nested file operations and rejection
of symlinks escaping the directory, fake rights narrowing and lexical escapes,
timer close, and cancellation before and after HTTP submission.

[observed] Collections implement insertion-ordered HashMap/HashSet, structural
hash lookup, all three collision policies, map entries, list fold/each/find/
zip/enumerate/take/skip/stable sort_by, and Patch helpers. Text and numeric
intrinsics implement scalar-count padding, Unicode case conversion, replace,
64-bit bit counts, u64 wrapping arithmetic, ties-to-even fixed formatting,
and fused multiply-add.

[observed] Newtypes and refinements use AST facts until integration. Contracts
check requires at entry and ensures at exit, including async functions;
old operands are evaluated once at entry and snapshot owned data and object
graphs. Assertions and failed contracts capture values during evaluation,
including function arguments, field/index reads, calls, boolean operands, and
arithmetic operands. Trap records contain `subexpressions: [{text, value}]`,
and test messages include the same observations. Short-circuited expressions
are not evaluated for reporting. Record update has an independently tested
runtime helper preserving unlisted fields and allocating fresh object identity.

[observed] The prelude's JSON/Number intrinsics also have dispatch. Untyped JSON
preserves numeric lexemes and the complete original token stream, including
string escapes and whitespace. Parsed children share the bounded input buffer;
forwarding an unchanged child retains its original token slice. Number-to-i53
conversion uses decimal integer arithmetic rather than an intermediate float.
Typed codecs cover primitives, bytes/base64, records, enums, options/results,
lists, fixed arrays, tuples, frozen values, maps, sets, newtype/refinement
ingress, and region accounting. Tests cover record round trips, exactness,
closed shapes, map/set/fixed-array decoding, and refinement failure on ingress.

## Integration gaps and stubs

[observed] No shared interface file was edited: no changes to `laser-core`,
`ast.rs`, `tables.rs`, `types.rs`, or `std/prelude.lsr`. This branch predates
other lanes' integrations. A two-dot diff against the advancing `iter2` branch
therefore shows their changes as absent; those are not deletions by this lane.
Integrate the lane commits rather than applying that two-dot diff as a patch.

[observed] These are all `LANE-STUB` sites:

| File | Integration action |
| --- | --- |
| `src/eval/program.rs`, alias predicate extraction | Replace AST TypeKind extraction with `Tables.refinements`; retain nominal newtype identity and underlying type information. |
| `src/eval/contracts.rs`, `contracted_body` | Replace FnDecl requires/ensures facts with `Tables.contracts`; preserve entry-time old snapshots and observation capture. |
| `src/eval/contracts.rs`, `record_update` | Connect `ExprKind::RecordUpdate` and `Tables.record_updates` to this helper, evaluating the base and each replacement once. This source syntax cannot execute in this checkout because the variant does not exist. |
| `src/eval/program.rs`, prelude record fallback | Replace the Request/Response fallback with checker-provided fields. Request now has method/origin/path/body. |
| `src/eval/amendment_tests.rs` | Change new-feature tests from parsed AST/default tables to checked tables after the new prelude and checks land. |
| `src/eval/lifecycle_tests.rs`, `amended_scheduler` | Same transition for migrated HTTP lifecycle fixtures. |
| `src/eval/capture.rs` | Inherited: prefer complete checker ClosureInfo to AST free-variable capture inference. |
| `src/session.rs`, `checked_program` | Inherited: remove the trait Clone mapping shim once shared builtin resolution consistently dispatches it. |

[observed] The reset-retirement fixture in `src/eval/pass2_tests.rs` also uses
parsed AST/default tables for its migrated HTTP call. It should move back to
checked tables with the other new-prelude tests.

[observed] Host HTTP still performs no real network I/O: the adapter reports
NetError.Failed before external execution. TLS/redirect handling is not supplied
by this zero-dependency runtime. Host randomness uses `/dev/urandom` on this
Unix host; a Windows adapter is not implemented. Host Fs uses std::fs and
canonicalization, not race-resistant directory descriptor operations against
concurrent hostile renames. Schema metadata for custom wire attributes and
substitution inside generic user declarations is not available in this
checkout. Schema encoding of an empty map cannot distinguish string-keyed
from other-keyed maps without that metadata and currently emits an object;
the checker integration must pass the declared key type. These limitations
are not covered up by the dispatch mirror, which tests dispatch, not every
possible Schema instantiation.

[observed] Pilot's public runtime interfaces changed: Value adds hash
collections, narrowed directory/HTTP capabilities, and a transparent JSON
source wrapper; CapKind adds Random/Env/Fs; FutureKind adds contract-aware
functions and resource waits; Wait adds timer, resolution, and scope-cancel
waits; World/FakeCaps/Operation carry the associated state. Trap now includes
`subexpressions` and derives PartialEq rather than Eq because snapshots contain
JSON floats. The workspace build verifies existing consumers compile.

## Decisions where the contract was incomplete

[inferred] These are lane decisions, not human-ratified changes to the specs:

- A failed `Unresolved.transfer` restores the original owner place. The prelude
  returns only `Err(Closed)` and cannot express returning the owner in its
  result. The checker must model failure ownership if it permits retrying that
  binding; transfer of a temporary to a closed resolver cannot return an owner
  through this signature and is caught as an unclosed obligation.
- Known commitment wins over subsequent waiter cancellation. Unknown outcomes
  have recovery identities `generation:operation`, distinct across operations
  and session generations. Cancelling resolve returns the owner without
  consuming a scripted answer. Queued lost acknowledgements skip reads.
- Origins allow DNS/IPv4 names and bracketed IPv6, with ports 1–65535. No user
  information, path, query, fragment, whitespace, or control character is
  accepted. Request paths must begin with one slash and cannot be an alternate
  authority or contain backslashes/control characters; bad paths trap with
  existing `E_TYPE_MISMATCH` before submission.
- Fake Fs roots normalize under `/`; host roots must be absolute. Directory
  names are relative and lexically normalized, rejecting every upward escape.
  `create` creates an empty file exclusively; `write` creates or overwrites a
  file; `seed` creates parent directories. Listings sort names. Directory
  metadata size is zero, and removing the capability root is rejected.
- SplitMix64 byte output is little-endian in eight-byte chunks; an incomplete
  chunk consumes a whole generator word. Empty padding fill leaves the string
  unchanged. Rust char case iterators may expand one scalar (e.g. ß to SS).
- Bit counts use the two's-complement 64-bit value, including i53; clz starts
  at bit 63 and clz/ctz of zero return 64. to_fixed delegates to Rust's exact
  fixed-format conversion and limits precision to 1,000,000 places with
  `E_OVERFLOW`; nonfinite values keep Rust's nonfinite spelling.
- Hash collections use ordered vectors with deterministic structural hashes
  and equality checks, so lookups are linear in this interpreter. Replacing
  an existing key preserves its insertion position. Their structural equality
  currently includes iteration order. sort_by is stable insertion sort with
  explicit propagation of comparator traps.
- Old object graphs are deep snapshots, preserving internal sharing/cycles
  with new snapshot identities. Each old expression node is evaluated once.
  Subexpression capture caps observations at 256, canonical text at 2,048
  characters, and each value at the existing state snapshot bounds (depth 16,
  1,024 values, 256 collection items, 4,096 string bytes). No user code runs to
  render an observation.
- JSON defaults are 1 MiB input and depth 128; requested depth is capped at
  512. Byte limits are checked before copying/decoding the input. Typed enum
  encoding uses a `tag` string and an optional `payload` array; duplicate keys
  in typed maps/records and duplicate set elements are rejected. Shape errors
  currently report `$` rather than a precise nested field path. Dynamic
  numbers can represent values beyond f64; explicit to_f64 follows Rust's
  conversion, while to_i53 rejects inexact/out-of-range values.

## Diagnostics

[observed] New runtime codes: **E_REFINEMENT**, **E_CONTRACT**. The corpus/CLI
owner must add or update their `laser why` pages when integrating.

[observed] The complete runtime code inventory (including existing codes)
is: E_ACCESS_CONFLICT, E_ASSERT_FAILED, E_ASYNC_STALLED,
E_CAPABILITY_NOT_PROVIDED, E_CONTRACT, E_DIVIDE_BY_ZERO, E_DOMAIN_INVALID,
E_FORGED_CAPABILITY, E_HOLE_REACHED, E_INDEX_OUT_OF_RANGE,
E_ITER_INVALIDATED, E_NONEXHAUSTIVE_MATCH, E_OVERFLOW, E_REFINEMENT,
E_REGION_ESCAPE, E_RESOURCE_UNCLOSED, E_STACK_OVERFLOW, E_TYPE_MISMATCH,
E_UNREACHABLE, E_UNRESOLVED_NAME, E_UNSUPPORTED, E_UNWRAP_ERR,
E_UNWRAP_NONE, E_USE_AFTER_MOVE. FsError/NetError/OpError/JsonError variants
are values, not new diagnostic codes.

## Goldens to re-record

[observed] These 40 existing goldens contain the renamed census fields.
They also gain `root_sets.unresolved`. HTTP fixtures need source migration
before re-recording. The orphan-cycle fixtures now pass unless their own
assertions fail; assertion failures additionally gain captured observations.

- `examples/subscription/negative/access_conflict.expected.jsonl`
- `examples/subscription/negative/ended_scope.expected.jsonl`
- `examples/subscription/negative/late_completion.expected.jsonl`
- `examples/subscription/negative/noop_mutator.expected.jsonl`
- `examples/subscription/negative/orphan_cycle.expected.jsonl`
- `examples/subscription/negative/trap_after_mutation.expected.jsonl`
- `examples/subscription/negative/wrong_listener_order.expected.jsonl`
- `tests/conformance/async/cancellation.expected.jsonl`
- `tests/conformance/async/clock.expected.jsonl`
- `tests/conformance/async/scope_order.expected.jsonl`
- `tests/conformance/async/scripted_net.expected.jsonl`
- `tests/conformance/capabilities/provided.expected.jsonl`
- `tests/conformance/determinism/mutator_real.expected.jsonl`
- `tests/conformance/determinism/replay.expected.jsonl`
- `tests/conformance/forms/sharing.expected.jsonl`
- `tests/conformance/holes/unreached.expected.jsonl`
- `tests/conformance/items/first_program.expected.jsonl`
- `tests/conformance/listeners/close_during_delivery.expected.jsonl`
- `tests/conformance/listeners/generation_fence.expected.jsonl`
- `tests/conformance/listeners/late_completion.expected.jsonl`
- `tests/conformance/listeners/registration_order.expected.jsonl`
- `tests/conformance/listeners/wrong_order.expected.jsonl`
- `tests/conformance/match/exhaustive.expected.jsonl`
- `tests/conformance/numeric/checked.expected.jsonl`
- `tests/conformance/numeric/divide_zero.expected.jsonl`
- `tests/conformance/numeric/overflow.expected.jsonl`
- `tests/conformance/regions/promote.expected.jsonl`
- `tests/conformance/resources/ended_scope.expected.jsonl`
- `tests/conformance/resources/using.expected.jsonl`
- `tests/conformance/retention/break_cycle.expected.jsonl`
- `tests/conformance/retention/detach.expected.jsonl`
- `tests/conformance/retention/orphan_cycle.expected.jsonl`
- `tests/conformance/strings/unicode.expected.jsonl`
- `tests/conformance/traps/access_conflict.expected.jsonl`
- `tests/conformance/traps/access_safe.expected.jsonl`
- `tests/conformance/traps/assertion.expected.jsonl`
- `tests/conformance/traps/iteration_invalidated.expected.jsonl`
- `tests/conformance/traps/iteration_safe.expected.jsonl`
- `tests/conformance/traps/partial_mutation.expected.jsonl`
- `tests/conformance/types/inout_visible.expected.jsonl`

## Governing context

[observed] The llp-orient context is the Draft root LLP 0000, an empty
foundation, and the current language/toolchain/v0 specifications. The relevant
constraints are [resources and ownership](llp/0001.002-fire-language.spec.md#88-resources),
[async outcomes](llp/0001.002-fire-language.spec.md#11-async-tasks-and-cancellation),
[unreachable graphs](llp/0001.002-fire-language.spec.md#87-cycles-retention-and-what-the-program-cannot-observe),
[capabilities](llp/0001.002-fire-language.spec.md#91-capabilities-as-values),
[contracts](llp/0001.002-fire-language.spec.md#12-tests-contracts-and-examples),
[trace observations](llp/0001.003-fire-toolchain.spec.md#32-the-trace),
[the v0 library](llp/0001.018-laser-v0-implementation.spec.md#6-the-v0-standard-library),
and the standing P1–P15 decisions in LLP 0007. The lane instruction explicitly
authorizes the amended runtime subset. No design document was promoted or new
process apparatus added. Hand-off is to the orchestrator for the concrete
checker/syntax/corpus integration points above; no additional LLP is needed.
