# Regions integration

## For the lead

At 549c1a092f, regions has no pending type declaration shared with
another group of this crate. The new records live in their sole K
consumers. Three cross-crate interfaces would allow further work.

| Caller | Needed from the shared owner | Test before switching |
|---|---|---|
| lib.rs | Core and core-eval need a common Scope handle for the live read destination, isolation and restoration during a lazy evaluation, and final publication to Turn. | Reenter the same component on a miss, then fail. Restore the prior reads and leave the cache unpublished. |
| gated.rs | Core keyed needs a single Instances writer with a suspendable parent and a child handle, including LocalWrites and kept hook completion. | Call a retained hook twice across a child, refuse a debit and check both charge balances and the restored parent. |
| template.rs | Core declarations and the evaluator need stable frame and program handles retained across window replay. | Reopen a shadowed fill after the initial render ends and verify its source context, dependencies and failure order. |

The [keyed inventory](../core/keyed/coverage.csv) still lists instances,
schedule and tree as untouched. The [evaluator description](../core-eval/README.md)
keeps observations with the caller. The adapter uses those actual
Rust services. A numeric index into an unrelated local buffer would
lose their lifetimes. Retest with the shared implementation as soon
as it is available. The native ABI also needs target-sized extents
or an agreed paging convention for projections above u32::MAX.
