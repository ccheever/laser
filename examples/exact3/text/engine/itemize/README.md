# exact-text itemize group

See [coverage](coverage.csv) and [evidence](evidence.json) for the three assigned files. Run `./check.sh` with the environment from the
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
| IsolatedShape::step, empty_run | TeItemizeShape, te_isolated_steps, te_empty_run | The caller drives a job by a single transition or to completion. Only a successful terminal return publishes glyphs. |
| SafeBits::{AllUnsafe, AllSafe, Inline, Heap}, is_safe | TeRunSafety, TeItemizeBuffer.flag_plan and probe, te_pack_safe, te_bit_safe | The cache owns safety words. AllSafe has no upper index bound. |
| CachedRun::new, build, clear_safety | TeItemizeCache, te_cached_run_new, te_clear_safety | The cache takes the glyphs and owns an optional ordered cluster table and safety tag. |
| CachedRun::cluster_start, safe_at | te_cluster_start, te_safe_at | Read-only queries borrow cache storage. |
| CachedRun::on_line, line_source, LineSource::{Cached, Shape} | te_cached_run_on_line, TeItemizeLine | The line job receives a glyph interval or takes an isolated job. |

All ranges are half open. UTF-8 byte positions and table indices are u32,
revision and aggregate byte counts are u64. Glyph floats travel as raw
u32 words. Input flow, resolved levels, grapheme tables and layout objects
belong to their producing groups. Host calls, Rust futures and conversion
of ABI rows into Rust values belong to the test adapter.

## Linking and ownership

The six files in join.txt use the lead's base 007 UTF-8 codec, layout
units, Unicode tables, cell accessors, grapheme routines and work counter.
The lead joins storage.lsrk via native.txt. Its seal operation appends the
private spans to K arenas, rolls back a failed append and publishes a
single TeItemization. Cache and isolated jobs keep local cursors while
the caller lends slices. On the native path TeItemizeBuffer in buffer.lsrk
owns the retained glyph arena. It exposes the rows only after publication.
Dropping the host session releases that arena, including after cancellation.

The Rust boundary supplies typed slices and owns the Rust-visible Vec,
Box and optional fields. It maps layout handles and flags, polls the
Shaper, drives checkpoints and converts returned spans. Group tests use
the stock upstream flow, bidi, Work and Parts implementations. In the
combined build the producers and work hooks come from the lead and other
groups. The Rust suite exercises the slice interface and the generated
native owner. The arena publication interface has its own K tests.

## Reproduction

Run `./check.sh` for the six stock recorders, byte comparison against
oracle/vectors, three K builds, Lean, wasm execution, the native owner and
the linked packages. The driver reuses a seeded result only for the same
compiler, harness and test source. Run `./check.sh sweep` to regenerate
the separate six-fault sample for each implementation file with kmutate.
Run it again after changing a fingerprinted input, before the main check.
Run `./check.sh bench` for the six raw pairs in bench.json. Use separate
ENGINE_SCRATCH directories for concurrent builds.

The group has 1,070 K implementation lines. Scaffolding consists of
367 lines of Rust adapter fragments, 380 lines of Rust probes, tests and
benchmark code, 508 lines of Python including staging and inline adapter
edits, 474 K test lines and 17 shell lines. These counts exclude generated
bindings and the shared engine harness. None count toward ported lines.
