# i3-origin-fix report

[observed] The brief is complete. All four fixtures and all six named Pilot
tests use legal view origins while preserving their original assertions. The
object-crossing origin rule is unchanged. The ambiguous enum derive reports
`E_AMBIGUOUS_FROM` without the spurious `E_MISSING_BOUND` for `From`.

[observed] Read `.lane/common.md`, `.lane/brief.md`, the specified prior lane
reports, AGENTS/rules/scope, and the governing design. The requested
`.lane/addendum-pass2.md` is absent; a worktree search found no alternate copy.
No instructions were inferred from that missing file. Work stayed in this
worktree, with no agents, branch changes, stash, push, or external dependencies.

## Governing context

[observed] Applied `llp-orient` to the corpus, Pilot composition tests, and
checker derive validation. Foundation is empty. Governing current documents
remain Draft: LLP 0001.019 §§1–3 and §5, its panel disposition, LLP 0007's
third iteration P26–P30, and LLP 0001.018 §§2–3 and §6. The prelude supplies
the existing async child-handler and view contracts. The constraints are
single-owner origins, reservations surviving return cleanup and caller use,
bidirectional read conflicts, and distinct payloads for derived conversions.
No design was changed or ratified; orientation handoff: none.

## Corpus changes and inspected goldens

[observed] Each rewritten runtime program was formatted, executed from its
fixture directory by basename, and its complete trace inspected against its
note before copying the output to the sibling `.expected.jsonl`. The corpus
runner then compared those goldens successfully. Only four goldens changed.

| Program | Original purpose and legal origin | Inspected trace observations |
| --- | --- | --- |
| `read/exclusive_callback.lsr` | First `read` touch must conflict with a live exclusive result captured by a borrowed callback. `Owner` is now a value containing `List<u8>`; outer object `Holder` contains it. `lend(inout holder.owner)` lends the value's storage, while `probe(read holder, callback)` touches the outer object. | Seq 5 acquires an exclusive view on owner 1, loan 1. Seq 6 traps with `E_ACCESS_CONFLICT`, “read conflicts with an exclusive view,” at `holder.owner.xs.len()` (line 22), before the callback's write. Trap result and zero pending operations remain. Collectable count remains 6. |
| `views/result_alias_write.lsr` | A second handle must not mutate backing before the returned view's last use. `Message` is a value containing `List<u8>` inside object `Mailbox`; `mailbox.message.header()` borrows that value, and `alias.message.data[0]` writes through the second mailbox handle. | Seq 5 acquires a shared view on owner 1, loan 1; seq 6 traps with `E_ACCESS_CONFLICT`, “write conflicts with an active view.” The caller's later assertion is not reached. Loan changes 0 → 1 because the value argument also has a call loan; collectable count changes 6 → 5. Pending operations remain zero. |
| `views/result_header.lsr` | Header lending and release at last caller use. `Message` becomes a mutable local value with its own `List<u8>` field. | Both assertions pass: first header is `AB`, mutation after its last use succeeds, next header is `ZB`. Shared acquisitions remain at seq 5 and 6 on owner 1; loans change 0/1 → 1/3. Test passes, ordinary resource close occurs, and final live/reachable/pending counts are zero. Collectable count changes 8 → 5. |
| `views/result_return_delivery.lsr` | A queued listener delivered during return cleanup must conflict before the caller's first use. `Message` is a value inside `Mailbox`; `header(mailbox.message, mailbox)` lends only the value parameter and captures the separate mailbox handle in the cleanup listener. | Seq 6 acquires the shared view, seq 7 emits listener 1's unchanged `return delivery` notification digest, seq 8 traps on the alias write, and seq 9 records the cleanup error while propagating `view#1[0..1]`. The call never reaches the caller assertion. Loan changes 0 → 1; collectable remains 10; pending operations remain zero. |

[observed] All four retain their original success/trap expectations. Source
spans move with the rewritten programs; complete enforcement, retention,
notification, and terminal records remain in the goldens. Fatal-trap retention
(live/reachable 1 in the three trap fixtures) is not reported as normal cleanup.
The alias-write runtime still supplies its existing zero-offset trap site;
this lane does not change runtime diagnostics.

[observed] Added `views/origin_through_handle.lsr`: `object type Buf` holds
`bytes`, and `fn share(p: Buf) -> []u8 @p { p.data.view() }` produces exactly
one `E_VIEW_ORIGIN`, at line 12's returned expression, with the existing
index-or-copy repair. It is a static negative with no runtime golden.
`shapes/ambiguous_from.lsr` now expects only `E_AMBIGUOUS_FROM`.
The existing corpus README now reflects the verified count and resolved
pending-I/O fixture status observed in this checkout.

## Named test migrations

[observed] All Pilot entries below are in
`crates/laser-pilot/src/eval/composition_tests.rs` and run with real checker
tables. Every original value assertion remains; no unchecked path was added.

| Test | Original purpose retained; legal-origin rewrite |
| --- | --- |
| `borrowed_callback_holding_mutable_view_conflicts_at_read_acquisition` | Mutable result conflicts with first read acquisition before callback execution. A value `Owner` owns the list inside object `Holder`; lend its value field, read the holder. |
| `borrowed_result_is_reserved_before_return_cleanup_delivery` | Shared result exists when `Delivery.close` writes through another handle. Lend a value `Owner` field and separately pass its holder alias into the cleanup resource. |
| `checked_callable_modes_and_view_aliases_use_checker_facts` | Callback `inout` still changes `[1]` to `[1,2]`; an alias of the returned view reads 3; after last use the backing can change to 4, be reborrowed twice, then change to 5. A value owner is wrapped in an object holder, preserving dynamic liveness coverage. |
| `inout_result_is_exclusive_before_cleanup_and_writable_in_caller` | Cleanup's alias read conflicts with the exclusive result. The trap arm uses a value owner inside a holder and a separate holder alias. The success arm uses a mutable local value: writing 3 through the returned view updates the original backing after the view's last use. |
| `nested_return_cleanup_sees_exclusive_result_reservation` | Both explicit nested `return` and conditional tail result must be exclusive during inner cleanup. Both variants now lend a value owner inside a holder; cleanup reads through a separate holder alias. |
| `result_view_blocks_second_handle_until_last_use` | Alias write while live traps; after last use mutation succeeds. The negative arm lends a holder's value field and mutates through the second holder handle. The positive arm uses a mutable local value and retains both the before/after assertions. |

[observed] In `crates/laser-sema/src/tests_composition_review.rs`, both generic
handler samples in `instance_messages_are_checked_after_body_inference` now
use `async fn`. Invalid/unresolved instance message types still produce the
boundary diagnostic and no recoverable entry; later-resolved `i53` messages
check cleanly and produce one recoverable entry.

## Checker change and regression

[observed] `ownership.rs` no longer rechecks an enum's derived `From` as an
ordinary structural bound after shape expansion. Enum expansion already
validates variant arity and payload uniqueness; its rejected conversion stays
absent from `from_impls`. All other derive checks remain in place, including
`From` on non-enum declarations. This introduces no broader acceptance of
ambiguous conversions.

[observed] New regression
`ambiguous_from_derive_reports_only_the_payload_conflict` first failed on the
original code with both `E_AMBIGUOUS_FROM` and `E_MISSING_BOUND`. It now checks
concrete and generic duplicate payloads, exactly one ambiguity diagnostic,
and absence of a generated conversion. A combined `From,Eq` derive still
reports the independent missing `Eq` bound. The checker change, regression,
handler migration, and static fixture expectation are committed as `4f735cf`.

## Validation

[observed] Passing commands and results on the completed changes:

| Command | Result |
| --- | --- |
| `cargo build --workspace` | Pass |
| `cargo test -p laser-sema --quiet` | 184 passed |
| `cargo test -p laser-pilot --quiet` | 172 passed |
| `cargo test --workspace --no-fail-fast` | 566 passed, zero failed; one existing manual performance test ignored |
| `laser --list-fixtures` and the workspace conformance tests | 133 main-corpus fixtures verified, zero unverified, zero failures; 12 subscription counterexamples also pass |
| `npm run check` | Pass, including all 22 caps regressions and LLP references/metadata |
| `laser test examples/data_module` | 7 passed |
| `laser test examples/field_evolution` | 4 passed |
| `laser test examples/key_encoder` | 4 passed |
| `laser test examples/subscription` | 15 passed |
| `laser test examples/worker` | 4 passed |
| `cargo fmt --all -- --check`, changed-fixture `laser fmt --check`, `git diff --check` | Pass |

[observed] Full workspace/check output and inspected raw fixture traces are
ignored local evidence under `.lane/`; the committed goldens and tests are
the portable evidence. No benchmark or native performance claim is made.

## Diagnostics, decisions, and integration

[observed] No new diagnostic code or production emission site was added.
The changed cases preserve `E_VIEW_ORIGIN`, `E_ACCESS_CONFLICT`,
`E_AMBIGUOUS_FROM`, and `E_OBJECT_ACROSS_INSTANCE`. The regression verifies
`E_MISSING_BOUND` remains for independent `Eq` failure while removing its
spurious `From` occurrence. Existing malformed enum derivation continues to
use `E_TYPE_MISMATCH` for invalid payload arity.

[inferred] Choices within the brief: use value records with existing list
range slicing; retain an outer object only where dynamic alias or read-scope
behavior is needed; carry that object's alias as a separate cleanup argument.
The Pilot samples retain their original `i53` element assertions, while the
four corpus samples use `u8`. Delegate enum `From` validity to its existing
expansion pass rather than inventing another error-state table. These are
test/implementation choices; no RFC or P26–P31 semantic gap was filled.

[observed] No changes to `laser-core`, `ast.rs`, `tables.rs`, `types.rs`, or
`std/prelude.lsr`; no shared interface changes. No runtime production code,
view-origin classification, or other lane's files changed. No missing work
or new stub remains. Existing cross-lane migrations in this checkout already
satisfy the async-handler contract and five-package validation. Integration
requires these commits on top of that checkout; keep the strengthened origin
rule and existing immutable-backing/range-view runtime fixes intact.
