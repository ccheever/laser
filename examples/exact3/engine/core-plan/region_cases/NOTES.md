# Region cases

## For the lead

No schema change requested. The test group joins no production fragments.
Use the existing session helpers, the catalogue adapter and the native
reader selection from native/tables.lsrk. The latter is reachable even
without an exact_native host.

When combining the evaluator's standalone facade with the session, export
the original type with `pub use exact_core::vm::action::ValueError;`.
The standalone mirror fails at the argument and write boundaries even
though its three variants are identical. The scratch adapter preserves
the K value check.

An eager scope.routes() loan in the core-eval facade marks item-only
keys as external dependencies. The debug check in core-regions at
template/delivered.rs:262 fails. See demand_routes in this group's
oracle/adapter/providers.py for a test-only way to request the loan
at the reached K call. The evaluator adapter's full-width scratch
allocations also affect byte budgets in the plan list tests. Keep
these measurements separate from the session-only overlay.

At the initial sizes in vendor/eval/oracle/adapter/bridge.rs:463,
the seven scratch vectors total 36,864 bytes per execution. That
exceeds the 32,768 byte one-cell allowance at 100 rows on its own.
The first-revision live measurement has a separate increase of 5,632
bytes for both one and 10,000 rows. It needs a retained-store audit.

At aa4e82d684 the root ledger stops before checking all groups.
The clocks row for live_time.rs references session/live_store.lsrk
and session/live_owner.lsrk. oracle/ledger.py prefixes these paths
with clocks/. Allow paths rooted at another assigned group when
resolving a cross-group provider. The region_cases rows themselves
pass with the unchanged script in an isolated inventory.
