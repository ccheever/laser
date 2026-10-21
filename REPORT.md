# i3-wire report — 2026-10-21

## Scope and orientation

[observed] Read `.lane/common.md` and `.lane/brief.md` in order. The requested
`.lane/addendum-pass2.md` is absent, both at arrival and at handoff. Applied the
available brief. Work stayed in this worktree; no agents, other machines,
branches, stashes, pushes, or external crates were used. Implementation
checkpoint: `3d441ba`. The final commit includes this report.

[observed] Applied `llp-orient` and `style`. Foundation is empty; the root and
current design documents remain Draft. Governing context is LLP 0001.019
§§1–5, including its panel disposition, LLP 0007's Third iteration P26–P31,
LLP 0001.018 §§2–3 and §6, the prelude, and the sema/Pilot/CLI lane reports.
The active constraints are the reservation rules of
[LLP 0001.019 §1](llp/0001.019-six-composition-improvements.rfc.md#1-zero-copy-apis-a-view-result-with-exactly-one-origin)
and [§2](llp/0001.019-six-composition-improvements.rfc.md#2-read-only-access-a-read-mode-enforced-by-what-the-scope-touched),
checked generation in §3, declaration summaries and captured authority in §4,
and separate child worlds and broker retirement in §5. The withdrawn read
counter, same-loop isolation, and empty default authority rules were not revived.
No design document or process apparatus was added. Orientation handoff: none;
the two existing-contract limitations below need their owners' attention.

## Verification

[observed] Final commands:

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo build --workspace` | Pass |
| `cargo test --workspace --no-fail-fast` | 506 passed, 0 failed; one existing manual budget test ignored; doc tests pass |
| `cargo test -p laser-pilot -p laser-sema -p laser-cli --no-fail-fast` | Pass: Pilot 151, sema 165, CLI 102; doc tests pass |
| `./target/debug/laser test examples/subscription` | 15 passed, 0 failed, 0 errors |
| `./target/debug/laser test examples/key_encoder` | 4 passed, 0 failed, 0 errors |
| `./target/debug/laser test examples/data_module` | 6 passed, 0 failed, 0 errors |
| `npm run check` | Pass: caps, 22 caps regressions, issues, LLP references and metadata |
| `git diff --check` | Pass |

[observed] Logs are ignored local evidence under `.lane/`: `baseline-tests.log`,
`final-build.log`, `final-workspace.log`, `final-owned-tests.log`,
`example-{subscription,key_encoder,data_module}.log`, and `final-check.log`.
Reproduce with the commands above; the logs are not required integration files.
All Rust source files remain below 1,500 lines. No example or conformance source
or golden was edited.

## Every stub's disposition

| Site from the briefs/reports | Disposition |
|---|---|
| CLI `interface.rs::expand` | Reads `Tables.expansions`; emits checked generated sources as `items[].source`. Supports a file's `Trait.of` selector through its declaring trait. No unavailable-expansion error remains. |
| CLI seven-facet adapter | Deleted. Publishes the seven strings from `Tables.summaries`, in RFC order, and hashes `InterfaceSummary::canonical()` with SHA-256. `summary_status` is `complete` when supplied, otherwise `unknown` with a null hash. `hash_use` remains `presentation`. |
| CLI purity and footprint adapters | Read `Tables.purity` and `Tables.footprints`. Missing purity is null, with `purity_origin: unknown`; supplied facts use `checker`. Unknown authority remains unknown, while a known empty footprint is `[]`. |
| CLI `stub_bodies.rs` | Uses `check_package_with_stubs`. Removed duplicate AST stubbing. Both six-file completeness probes still pass without copying full-body facts into the stubbed check. |
| CLI `session.rs::instance_trace` and refusal test | Calls `Session::instance_trace`. Replies contain `instance` and `records`; parent `trace` stays separate. Checked protocol coverage exercises child fault, restart, retained incarnation records, and a healthy parent. Malformed IDs and stale generations retain their existing errors. |
| CLI panic adapter in `backend.rs` | Deleted, including the panic-hook installation/export. Parser, checker, printer, and evaluator calls are direct; no `todo!` entry points remain in the crates. |
| CLI returned-error trace scan | Deleted. Pilot's `RunReport.returned_error` supplies the explicit copied error snapshot. |
| CLI `nodes.rs` / `session_names.rs` record-update traversal | Already implemented on arrival. Existing positional-query and retained-root/shorthand regression tests pass. No replacement traversal was needed. |
| CLI fake installation / `deliver_net` | Added atomic Pilot `Session::install_fakes`; the session owns and replaces its completion queue. Removed the CLI queue, pending-operation heuristic, and delivery loop. Existing replacement, failure atomicity, reset, and step tests pass. |
| CLI retention spelling adapter | Deleted. Pilot already supplies `unreachable_cycles`; the CLI forwards the census unchanged. |
| Pilot `access.rs::read_binding_scopes` | Checked `read_paths` gate propagation; normalized and inferred modes come from checked signatures. Pattern-derived read occurrences acquire using the current call's read scopes. Assignment updates inherited scope state. A fresh value computed using a scalar read does not inherit the input's read restriction. AST-only propagation survives solely in explicitly unchecked unit-test execution with empty tables. |
| Pilot result-origin adapter | Uses `view_origins`, per-call `view_loans`, and new `view_returns` facts. Exclusive result reservations are acquired before cleanup, including nested tail blocks and early returns. No source `At` annotation is interpreted at runtime. |
| Pilot AST-suffix view liveness | Deleted. Uses `view_binding_last_uses` and `view_temporary_last_uses`; live aliases, returned values, operands, borrowed captures, and other task frames retain their guards. Checked alias and loop regressions pass. |
| Pilot closure-mode adapter | Ordinary closures retain checked `Ty::Fn.param_modes`; generated bound methods use checked `FnSig` modes. Both call preparation and closure binding honor these modes. |
| Pilot declaration-based `?` conversion | Deleted. Dispatches `try_conversions`, preserving `try_conversion_args` and the current type substitutions. Checked sync, async, and generic error-conversion tests pass. |
| Pilot generated-source fallback | Deleted. Executes `GeneratedBody::{Projection,Patch,Variant,TraitAdapter}` by their real DefIds. Nested projections call the recorded conversion; frozen patches reconstruct/rebind the target; adapter fields share one receiver cell and retain provided authority. No synthetic source parsing or generated-name dispatch remains. |
| Pilot composition fixtures | Accepted fixtures now check through sema before execution. Corrected resource declarations, explicit effects/uses, obligation handling, supported await statements, and mutable-view construction. Three deliberately unchecked defensive fixtures remain, listed below with exact checker codes. |
| Pilot patch-schema fixture | Uses an actual checked `Article.patch` declaration and real generated field types/patch marker. No test table mutation remains. |
| Pilot `instances.rs::abandon` | **One justified `LANE-STUB` remains.** `Dir.read` is synchronous in the fixed prelude, so there is no pending filesystem read to retire. Broker retirement uses a pending HTTP operation in a defensive fixture; checked child tests exercise synchronous filesystem sharing. The allowed scope does not authorize changing the prelude contract. |

[observed] `rg -n 'LANE-STUB' crates/laser-pilot crates/laser-cli` returns exactly
the justified `instances.rs` comment. There are no CLI stubs.

## Missing facts and shared interfaces

[observed] Two missing facts were exposed by runtime integration:

1. **Closure parameter bindings lost contextual modes.** `Ty::Fn` preserved
   modes, but `ownership.rs::closure` bound every parameter as Default.
   Bindings now inherit the expected mode, including inout mutability, read
   flow/binding facts, and owned-resource obligations. A checker regression
   checks all three; the checked Pilot callback test mutates the caller's list.
   This populates existing metadata; no signature or type shape changed.
2. **Nested cleanup lacked the returned-view acquisition point.** Added
   `Tables.view_returns: HashMap<NodeId, DefId>`, mapping returned expressions
   and result-producing tail blocks to their function. The checker records
   these alongside origin checking; Pilot consumes them before lexical cleanup.
   This closes the read-through-an-alias gap for exclusive results returned
   through nested blocks. No origin-validity rule was weakened.

[observed] Shared-file changes: `laser-sema/src/tables.rs` gains only the
`view_returns` field above. `laser-core`, syntax `ast.rs`, semantic `types.rs`,
and `std/prelude.lsr` are unchanged. The other sema changes are confined to
`check/access.rs`, `ownership.rs`, and the closure-mode regression in
`tests_composition.rs`.

[observed] Pilot interfaces changed:

- `RunReport.returned_error: Option<Json>` is an owned observation, not a heap
  handle. CLI no longer infers it from trace ordering.
- `Session::install_fakes(Vec<Completion>, FakeState) -> RuntimeResult<()>`
  validates state before replacing the queue. `Session::net_script()` returns
  the remaining script for isolated session tests. Existing append-style
  `install_net` remains for its existing callers.
- `Payload::Closure` gains checked `modes`. `Payload::BoundMethod` holds the
  method DefId, shared receiver Place, and captured capability environment;
  heap reference traversal accounts for both receiver and captures.
- `Program` loses synthetic generated-function/name/capture/mode maps. Patch
  identities come directly from checked tables. The workspace build verifies
  all consumers of these Rust interfaces.

[observed] Query/protocol consumers must accept the checker-rendered facet
strings and their length-delimited canonical hash, instead of the old partial
JSON adapter. The status and hash intentionally describe declaration facts;
they do not establish Sunfish caching or universal separate compilation.

## Failure sort

### (a) Defects fixed

[observed] The initial workspace tests passed, but the new-feature tests used
empty tables and query tests asserted unavailable/partial fallbacks. Checking
those programs exposed invalid fixtures and generated dispatch gaps; these
are fixed as described above. Additional regressions caught missing closure
parameter modes and nested-return acquisition points. Query expectations now
assert real checker output, rather than blessing a changed runtime trace.

[observed] `laser test examples/subscription` initially failed with 22 checker
errors and three negative test failures because it combined independent
negative programs with the package. For a directory with a Laser manifest,
`test` now uses the existing query/stub package discovery policy, excluding
`negative` and nested packages. The regression requires all 15 positive tests
and zero package errors, and separately verifies that explicitly checking the
negative resource fixture still fails. Arbitrary input directories and direct
negative paths retain their existing behavior.

### (b) Corpus/golden work for the corpus lane

[observed] **No remaining failing corpus/golden test on this checkout.** Both
conformance aggregates and the subscription negative-corpus runner pass in the
final workspace run. No re-recording, expectation widening, source migration,
or edits under `tests/conformance` or `examples` were performed by this lane.
The corpus lane can add composition coverage independently using the checked
programs in `eval/composition_tests.rs` as examples.

### (c) Other limits and deliberately unchecked evidence

[observed] No remaining workspace failure. One existing performance-budget
measurement remains ignored by the normal suite.

[observed] Three composition fixtures explicitly assert checker rejection before
running with empty tables to exercise runtime defenses:

- `read_handle_clone_cannot_regain_write_authority`: exactly `E_READ_WRITE`;
  tests defense against a cloned read handle attempting mutation.
- `child_fault_retires_pending_io_abandons_obligations_and_restarts` and
  `child_fake_adapters_share_scripts_and_message_payloads_are_copied`: exactly
  `E_TYPE_MISMATCH`, because the fixed spawn signature accepts a synchronous
  handler and these broker fixtures supply an async function item. They prove
  runtime isolation/retirement behavior, not source acceptance. A separate
  checked synchronous-handler test and the CLI session test prove the supported
  fault/restart/copied-message/child-trace path.

[observed] The preexisting checker conservatively rejects a view-producing `if`
whose one arm explicitly returns and whose other arm yields the view, with
`E_VIEW_ORIGIN`. The accepted equivalent is an early-return `if` followed by a
view tail. Both early-return and implicit branch-tail cleanup are tested using
accepted programs. This origin-analysis limitation needs the checker owner;
no static origin rule was changed in this wiring lane.

## Decisions and integration notes

[inferred] Where the brief left representation choices open:

- Keep one generated execution representation: checked lowering descriptors.
  Pilot's ordinary value snapshots implement field copies while preserving
  nested handle identity; these tests make no native copy-cost claim.
- Retain one receiver cell for all trait adapter fields. This preserves inout
  receiver updates and keeps captured capabilities reachable after provision ends.
- Use checker-selected enclosing statements as lifetime boundaries. This is
  conservative liveness, not a new path-sensitive borrow solver. Nested reads
  keep their own reservations; the touched set makes no consistency promise
  about unread objects.
- Empty child-trace results represent an unknown/not-yet-traced instance ID,
  matching Pilot's existing accessor. Negative/malformed IDs and stale execution
  generations are rejected; fetching child records does not consume them.
- Reuse package discovery rather than adding a second fixture registry.
  The independent negative corpus remains separately runnable.
- Preserve the synchronous prelude and document the async-handler/filesystem
  limits instead of altering signatures or weakening checker acceptance.

## Diagnostic inventory

[observed] No new E_/W_/N_ code was introduced. The CLI now explains the existing
checker note `N_READ_SELF`. Removed fallback producers no longer emit
`E_UNSUPPORTED` for generated expansion or child-trace retrieval. Added runtime
paths use existing `E_TYPE_MISMATCH`, `E_CAPABILITY_NOT_PROVIDED`, and
`E_UNRESOLVED_NAME`; reservation failures remain `E_ACCESS_CONFLICT`.

[observed] CLI forwards parser/checker/Pilot diagnostics unchanged. The complete
embedded vocabulary, covering the owned CLI/runtime diagnostic surface, is:

`E_ACCESS_CONFLICT`, `E_AMBIENT_AUTHORITY`, `E_AMBIGUOUS_FROM`, `E_ANNOTATION_DISAGREES`, `E_ARITY`, `E_ASSERT_FAILED`,
`E_ASSIGN_IMMUTABLE`, `E_ASYNC_STALLED`, `E_AWAIT_OUTSIDE_ASYNC`, `E_BAD_ESCAPE`, `E_BAD_LITERAL`, `E_BREAK_OUTSIDE_LOOP`,
`E_CANNOT_INFER`, `E_CAPABILITY_NOT_PROVIDED`, `E_CAPTURE_AUTHORITY`, `E_CLOSURE_CAPTURES_VIEW`, `E_CONTRACT`, `E_CONVERSION_FAILED`,
`E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`, `E_DOMAIN_INVALIDATED`, `E_DUPLICATE_DEFINITION`, `E_EFFECT_NOT_DECLARED`, `E_FORGED_CAPABILITY`,
`E_HOLE_REACHED`, `E_IDENTITY_DUPLICATE`, `E_IMPLICIT_CONVERSION`, `E_INDEX_OUT_OF_RANGE`, `E_INFERENCE_BUDGET`, `E_INOUT_OVERLAP`,
`E_INTRINSIC_OUTSIDE_PRELUDE`, `E_INVALID_TRY`, `E_ITER_INVALIDATED`, `E_KEY_NOT_FOUND`, `E_LONE_SURROGATE`, `E_MISSING_BOUND`,
`E_MISSING_FIELD`, `E_MOVE_OUT_OF_PLACE`, `E_NONEXHAUSTIVE_MATCH`, `E_NOT_CALLABLE`, `E_NO_METHOD`, `E_OBJECT_ACROSS_INSTANCE`,
`E_OBJECT_IN_FROZEN`, `E_OVERFLOW`, `E_PRIVATE_ITEM`, `E_PROFILE_NOT_FIRST`, `E_PROFILE_REQUIREMENT`, `E_READ_ESCAPE`,
`E_READ_WRITE`, `E_REFINEMENT`, `E_REFINEMENT_FAILED`, `E_REGION_ESCAPE`, `E_RESOURCE_IN_OBJECT`, `E_RESOURCE_IN_REGION`,
`E_RESOURCE_UNCLOSED`, `E_RESULT_DISCARDED`, `E_SHADOW_SAME_BLOCK`, `E_STACK_OVERFLOW`, `E_TEST_NONDET_UNDECLARED`, `E_TYPE_MISMATCH`,
`E_UNEXPECTED_CHARACTER`, `E_UNEXPECTED_EOF`, `E_UNEXPECTED_TOKEN`, `E_UNKNOWN_FIELD`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`,
`E_UNSUPPORTED`, `E_UNSUPPORTED_TARGET`, `E_UNTERMINATED_STRING`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, `E_USE_AFTER_MOVE`,
`E_VIEW_ACROSS_AWAIT`, `E_VIEW_ORIGIN`, `E_VIEW_STORED`, `N_INCOMPLETE`, `N_READ_SELF`, `W_CONTRACT_ASSERTED_NOT_PROVED`,
`W_READ_REDUNDANT`.
