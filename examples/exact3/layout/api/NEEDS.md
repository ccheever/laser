# K interfaces needed from other crates

The unit dependency is available. The port uses the owner's unchanged
`vendor/layout/unit/lib.lsrk` at the revision in its SNAPSHOT. The page
and bookmark work needs no new external type.

## Solver providers

The API owns the request, frame lifetime, result and refusal. Each
provider owns its concrete continuation. These requests are for the
built-in paths through `layout/api/src/job.rs` (1,489 lines),
`layout/api/src/job/cold.rs` (931) and
`layout/api/src/incremental/revalidate.rs` (449). Each provider
serves the same 2,869 lines. Custom solvers remain callers of the API.
These consumers must stay optional to avoid a dependency cycle.

| Owner | Rust type | K needed at the call site |
| --- | --- | --- |
| layout/block | BlockFrame and MeasuredBlockFrame | Bind the owner's LbBlockFrame and LbMeasuredBlockFrame to a factory, a resumable step and the cold inline offer with a tree and cache loan. |
| layout/flex | FlexFrame | Bind FxFrame to factory, step, pool reset and recycling under the current node and question. |
| layout/grid | GridFrame | Bind GdFrame to factory, step and cold dispatch. The lanes splice consumes the ordered overlay view in `layout/grid/src/lanes/incremental.rs`. |
| layout/columns | Columns | Supply a resumable LcFrame entry and the corresponding finish and release calls. |

The neighboring ports already contain frame code. A local frame or a
test wire alone does not provide the common live call. Use the owner's
published version at the consumer when that interface is available.
No concrete provider record is redeclared here.
