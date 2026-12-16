# exact-text itemize group

The interface below is the port target. [Coverage](coverage.csv) records the
part already exercised. Run `./check.sh` with the environment from the
[port guide](../../../PORTING.md) and `RUST_TREE` set to the Exact3 pin.
The lead supplies the common modules and test driver.

| Rust interface | K counterpart | State and publication |
|---|---|---|
| Run, Itemization, Itemization::context | TeRun, TeItemization, te_itemize_context | The paragraph owns the published run and context spans. A missing context is 0xffffffff. |
| InlineBox, InlineEdge, InlineEdge::advance, Edge | TeInlineBox, TeInlineEdge, te_inline_advance, TeEdge | The itemizer owns the open stack, decoration sums and paired splits. Layout owns the node and alignment identities. |
| itemize, itemize_steps | te_grapheme_boundaries, te_itemize_steps | The preparation task owns work, input loans and staged tables. The fallback provider sees the whole paragraph and one target at a time. |
| block_ellipsis | te_block_ellipsis | The shaper receives the ellipsis paragraph and request by value or loan. |
| Joining::{VirtualJoiner, WholeRun}, joining_run, hidden | TeJoining, te_joining, te_hidden | Joining defaults to 1. Predicates have no state. |
| runs_glyph_equal | te_runs_glyph_equal | Borrow two glyph lists and compare raw words. |
| Edges, isolated, isolated_steps, collect_request | TeEdges, te_isolated_steps | One isolated job owns its stage, target, virtual text, source map, retry and projection. The provider owns pending work. |
| IsolatedShape::step, empty_run | TeIsolatedShape, te_isolated_steps, te_empty_run | The caller drives a job by a single transition or to completion. Only a successful terminal return publishes glyphs. |
| SafeBits::{AllUnsafe, AllSafe, Inline, Heap}, is_safe | TeSafeBits, te_pack_safe, te_bit_safe | The cache owns safety words. AllSafe has no upper index bound. |
| CachedRun::new, build, clear_safety | TeCachedRun, te_cached_run_new, te_clear_safety | The cache takes the glyphs and owns an optional ordered cluster table and safety tag. |
| CachedRun::cluster_start, safe_at | te_cluster_start, te_safe_at | Read-only queries borrow cache storage. |
| CachedRun::on_line, line_source, LineSource::{Cached, Shape} | te_cached_run_on_line, TeLineSource | The line job receives a glyph interval or takes an isolated job. |

All ranges are half open. UTF-8 byte positions and table indices are u32,
revision and aggregate byte counts are u64. Glyph floats travel as raw
u32 words. Input flow, resolved levels, grapheme tables and layout objects
belong to their producing groups. Host calls, Rust futures and conversion
of ABI rows into Rust values belong to the test adapter.
