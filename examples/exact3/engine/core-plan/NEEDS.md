# Provider requests

Paths below are relative to `engine/core-plan/src/`. Counts refer to
whole physical files. Rows overlap across interfaces. The counts
measure callers waiting on each interface, not credit for a port.

| Owner | Rust type | K interface needed | Waiting rows | Lines |
|---|---|---|---|---:|
| exact-plan | Plan, Value, SlotsId | Loan a decoded plan and retain, clone and release its typed slot values across sessions. Include text, option, list, record and exceptional values. Bridge the existing PlanValue pool to arbitrary stored values. | links.rs, state.rs, state/actions.rs, state/boot.rs, state/hooks.rs, state/mount.rs, state/settlement.rs | 5,484 |
| exact-core | vm::Admission, Counts | Borrow the accepted construct map with stable name and count pairs during repeated boots. Retain the same admission and expose the existing ordered map to callers. | state/boot.rs, state/mount.rs | 1,222 |
| exact-core | demand::bindings::Bindings, Candidate, keyed::instances::Context | Loan graph slots by id with staged overrides, commit and roll back subscriptions, and expose component-local cells by instance. | state.rs, state/actions.rs, state/hooks.rs, state/mount.rs, state/settlement.rs, state/timers.rs | 5,282 |
| exact-core-eval | Scope, Step, Demand, ReadSite | Invoke the evaluator with host slot callbacks and an editable ordered read set. Return nested step, trap and demand payloads through typed loans. | state.rs, state/actions.rs, state/hooks.rs, state/mount.rs, state/settlement.rs, state/timers.rs | 5,282 |
| exact-core | Turn, scene_delta::Field, style_ir::StyleOperand | Lend a live turn and its field, set a validated operand or clear it, publish a tracked choice, and return CoreFault to the same caller. | state.rs, state/hooks.rs, state/mount.rs, state/settlement.rs | 4,649 |
| exact-core | keyed::instances::Instances, keyed::tree::Node, scene_names::RegionPosition | Keep occurrence identity, live nodes, parent and cut in an owner. Replace the whole set or install a keyed patch on commit. Loan the selected window or outer instances for a read. | state.rs, state/hooks.rs, state/mount.rs, state/settlement.rs | 4,649 |
| exact-core-regions | template::Template, template::Hook | Lend a program with its template to the selected renderer and visit kept rows or nested windows with a live hook. | state.rs, state/hooks.rs, state/mount.rs, state/settlement.rs | 4,649 |
| exact-core-regions | mounted::Sites, EventError | Retain a live mounted region and its program and row handles across render, dispatch, replacement and teardown. | state.rs, state/hooks.rs, state/mount.rs, state/settlement.rs | 4,649 |
| exact-core | Turn, TimeWrite, scene_names::Names | Lend staged time writes and liveness, accept or refuse text reservations and name updates, and commit or abandon the turn with the candidate image. | live_time.rs, state.rs, state/mount.rs, state/settlement.rs, state/turns.rs | 4,641 |
| exact-core | layout_seam::SessionInputs, Constraints, CoreSession | Transfer the selected layout driver and host inputs, boot a session, and commit or refuse a candidate turn with its exact error. | state.rs, state/boot.rs, state/mount.rs, state/settlement.rs, state/turns.rs | 4,252 |
| exact-core-data | host_facts::HostFacts, kept::KeptImage | Loan optional initial facts and kept answers to the same mounted owner and carry the selected environment through resize. | state/boot.rs, state/mount.rs, state/turns.rs | 1,825 |
| exact-core-eval | routes::ViewportGeometry | Borrow the complete split geometry during boot and viewport replacement, including an explicit host override. | state/boot.rs, state/mount.rs, state/turns.rs | 1,825 |

Existing provider code in `vendor/` supplies plan pool operations,
evaluation primitives, viewport projection and static region sites.
These requests concern the remaining live ownership and call
boundaries. `RootSettings`, `Admitted` and `PlanRef` belong to this
crate. Host implementations of RootSettings remain arbitrary callers.

The 3dfd1fda9d provider refresh includes exact-core's
`shared/style.lsrk` for computed style rows, `session/turn.lsrk`
for turn gates and `demand/bindings.lsrk` for ordering and staging.
It also includes exact-plan's `shared/records.lsrk` and
`shared/rows.lsrk` for decoded or lent schema tables. These are in
`vendor/`. Live turn, graph and full plan lifetimes in the rows
above still cross the host boundary.

The PlanRef allocation table is published by this crate. The
exact-plan provider still needs to lend, clone and release an
opaque Plan payload. The exact-core-engine holders in app.rs,
lib.rs, publication.rs and style_snapshot must use the same
table for Arc clones, edits and drops. Their current direct Arc
operations bypass this crate. This affects links.rs, state.rs,
state/actions.rs, state/hooks.rs and state/mount.rs (4,346 lines).

For the 4,317 lines in state.rs, state/actions.rs, state/hooks.rs,
state/settlement.rs and state/turns.rs, exact-core-data owns Send.
It needs to lend the pc, mutation index, source and argument values,
check the arguments after the full evaluator body, and consume
the send only on settlement. A CpIntentRow stores a loan to this
payload. The plan Value requirement above also applies to the
write and command loans in these files.

For the 2,602 lines across state/append.rs, state/rows.rs,
state/rows/install.rs, state/rows/remade.rs and state/rows/runs.rs,
the rows group needs the following operations for one mounted
generation. Exact-plan owns heap-preserving Value loans. Exact-core
owns keyed parent, slot and generation handles and Instances patch
commit or discard. Exact-core-eval owns Scope read-set save and
restore. Exact-core-regions owns nested frame calls. Exact-core-data
must keep the landing suffix, read cell and editable ledger alive
through the append comparison. These rows overlap across providers.

At 03cc742837 the original plan tables and typed rows, compound
values, builder, evaluator and redirect modules are in vendor.
The CLI loan uses the new table readers directly. The shared
evaluator offers ce_eval_resume for payload requests, ce_rebase
for buffer growth and separate nested jobs. Its caller still
supplies the mutable host graph, marker bindings and reader context.
