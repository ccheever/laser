# Lane 3d — second Pilot review fixes

[observed] Work is confined to `crates/laser-pilot/` and this report. No dependencies, shared checker interfaces, prelude declarations, examples, or goldens were changed. The implementation commit is `d523ce6`; the final commit adds this report, the final close/join regressions, and a source span for implicit-cleanup refusal traps.

## Findings and evidence

| Finding | Reproduction and resulting behavior |
|---|---|
| S1 | The old lifecycle test explicitly expected `Ok(9)` after a cleanup assertion trap. Its replacement verifies `E_ASSERT_FAILED`, invalidation, and no caller notification after the trap. Fatal cleanup traps override return/break flow. |
| S2 / G4 | The old implementation copied the object payload through `heap.read` and allocated another object. The checked identity regression failed before the fix. P3 governs: derived object clone now copies the handle without reading the payload. A callback may copy that handle, but reading/cloning its exclusively lent field still traps `E_ACCESS_CONFLICT` through `World::read`. Both earlier clone tests now assert identity and shared mutations; value/container copies remain structural. |
| S3 / G2 | The old lifecycle fixture accepted four refused cleanups as successful control flow, and the code rooted their resources under `refused_cleanup:*`. Refusal now emits a cleanup error record and traps `E_RESOURCE_UNCLOSED`; no untyped `Result` is injected and no refusal root is created. Checked cases cover ordinary tails, explicit returns, breaks, and explicit/implicit existing errors. The cleanup record preserves the propagating value/error as well as the refusal. |
| S4 / G3 | The checked outstanding-join test previously received the wrong result after scope close; the detached-task test observed `Unit` instead of `7`. Task completion and logical close now preserve the actual result, including `Err(Cancelled)`. Outstanding join futures retain results through the task resource; successful await releases that retention. Closed tasks are excluded from census roots. Cancellation of a join does not close its target, including when the target finished before delivery. |
| S5 | Checked explicit synchronous close previously lost `Ok(())`; asynchronous close eagerly ran its body and returned a non-future. Explicit close now preserves its declared result and lazy future. Tests cover both `await r.close()` and separately saved futures, handle openness, and exactly-once body execution. Automatic cleanup alone awaits the close future; a regression checks that return values stay rooted during that suspension. |
| S6 | The checked partial-move regression previously trapped `E_USE_AFTER_MOVE` on a sibling. Projections now inspect aggregate structure, then validate the selected place, reading handles through the world when crossing them. Tests cover both `p.b` after moving `p.a` and `o.inner.n` while `o.inner.xs` is lent. |
| S7 | Removing the lifecycle helper's fallback revealed four checker-rejected fixtures. `source_scheduler` now requires a clean check; deliberate defensive tests use `unchecked_scheduler`, which asserts the exact diagnostic-code multiset and refuses an empty expectation. The orphan-cycle integration test now also uses checked tables and a valid `main(caps: Caps)` signature. |
| S8 | The checked byte-view regression previously failed indexing; iteration had no bytes case. Byte-backed view indexing and iteration now produce `u8` elements. Tests cover indexing, a byte sum, and empty iteration. |
| S9 | Checked float conversion previously trapped `E_TYPE_MISMATCH`. Integer `try_from` now truncates toward zero, rejects nonfinite inputs, and checks the destination range. Tests include fractional signed bounds, negative fractions to unsigned types, i64/u64 upper boundaries, NaN, and infinities. |
| G1 | A baseline CLI session parked an old fetch, reset, installed one 200 response, then started a new fetch. The response retired the old operation while the new evaluation stayed pending. Saved old-generation buffers/tokens now retire in their own delivery pass without consuming the new script. A checked source regression verifies the new fetch completes, one old-generation retirement is emitted, and no live operation remains pending. |
| G5 | A baseline checked source pattern with magnitude `1 << 127` panicked with “attempt to negate with overflow,” leaving the scheduler waiting. Negative patterns now special-case `i128::MIN`, use checked magnitude conversion otherwise, and treat larger magnitudes as nonmatches. Checked regressions cover the boundary, u128 maximum (formerly capable of wrapping to a match), and an ordinary negative match. |

[observed] All reported items were reproduced; none is classified as not reproducible. S2's suggested payload-copy repair is superseded by the explicitly required P3 handle-copy behavior in G4.

## Validation

[observed] These commands pass:

- `cargo fmt -p laser-pilot`
- `cargo build --workspace`
- `cargo test -p laser-pilot` — 83 tests
- `cargo test --workspace` — includes CLI conformance and session suites; no unrelated failures
- `./target/debug/laser test .lane/sub-pos` — 10/10
- `./target/debug/laser test examples/key_encoder` — 4/4
- `npm run check`
- `git diff --check`

[observed] Compared baseline and revised CLI outputs for runtime fixtures under `tests/conformance`, the subscription negative fixtures, and the subscription/key-encoder packages, excluding revision/timing fields. No existing runtime fixture output changed. **Affected goldens: none.** No golden was edited. Logs and the baseline binary used for reproduction remain in ignored `.lane/` files.

## Policy choices and integration

[inferred] Total cleanup policy: an implicit refusal fails the `using` with a cleanup error record plus `E_RESOURCE_UNCLOSED`, invalidating the domain. An explicit refusal preserves the declared `Err` and the open resource. This uses the brief's trap alternative instead of guessing an enclosing function's error type or inventing an accountable drain.

[observed] This checkout's checker still accepts fallible `using` resources. Lane 2c's stricter total-cleanup rule is not present here. After integration, keep ordinary fixtures checked; if that rule rejects the refusal cases, move only those defensive cases to `unchecked_scheduler` with the actual expected diagnostics. The runtime must continue to reject implicit refusal even for deliberately unchecked input.

[observed] Remaining explicitly unchecked cases assert:

- `E_UNSUPPORTED`: nested expression await and assignment await, rejected as `await-in-expression`.
- `E_UNSUPPORTED`: capturing a join future, currently diagnosed as capture of a resource owner. Both interrupted-join schedules exercise this defensive runtime path.
- `E_USE_AFTER_MOVE`: retrying an explicitly refused close; the runtime keeps ownership readable, but this checker considers the first close consuming.

[inferred] For the addendum, retain v0's existing checker restriction on expression-position await. Pilot also retains its existing world-owned frame and operand stacks, including defensive support tested with the explicit unchecked fixtures. Finished tasks clear frames, operands, and start captures; the fake Net pending roots remain separate buffers/tokens. Existing cancellation, pending-point census, after-drain census, deterministic scheduler, and explicit thread-stack-size behavior remain in force.

[observed] Public Pilot representation additions: `FutureKind::Close { resource, future, owner }` records deferred custom close and its original owner; `TaskRecord::join_pending` distinguishes an outstanding join's result retention. No shared AST, sema-table, or core interface changed. The scheduler retains historical task outcomes without treating detached/closed results as census roots. No new lane stub was added.

## Diagnostic codes

[observed] No new diagnostic identifier was invented. `E_RESOURCE_UNCLOSED` is newly emitted by Pilot for implicit cleanup refusal and already has the repository's checker/why definition.

[observed] The Pilot source emits these codes: `E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_ASYNC_STALLED`, `E_CAPABILITY_NOT_PROVIDED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`, `E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_INDEX_OUT_OF_RANGE`, `E_ITER_INVALIDATED`, `E_NONEXHAUSTIVE_MATCH`, `E_OVERFLOW`, `E_REGION_ESCAPE`, `E_RESOURCE_UNCLOSED`, `E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, and `E_USE_AFTER_MOVE`.
