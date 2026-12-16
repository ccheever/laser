# exact-text itemize group

See [coverage](coverage.csv) and [evidence](evidence.json) for the three assigned files. Run `./check.sh` with the environment from the
[port guide](../../../PORTING.md) and `RUST_TREE` set to the Exact3 pin.
The lead supplies the common modules and test driver.

| Rust interface | K counterpart | State and publication |
|---|---|---|
| Run, Itemization, Itemization::context | TeItemizeParagraph, TeRun, TeItemization, te_itemize_context | The paragraph owns the published run and context spans. A missing context is 0xffffffff. |
| InlineBox, InlineEdge, InlineEdge::advance, Edge | TeInlineBox, TeInlineEdge, te_inline_advance, TeEdge | The itemizer owns the open stack, decoration sums and paired splits. Layout owns the node and alignment identities. |
| itemize, itemize_steps | TeSchedule, TeShapeWait, te_grapheme_boundaries, te_itemize_steps | The preparation task owns work, input loans and staged tables. The fallback provider sees the whole paragraph and one target at a time. |
| block_ellipsis | te_block_ellipsis | The shaper receives the ellipsis paragraph and request by value or loan. |
| Joining::{VirtualJoiner, WholeRun}, joining_run, hidden | TeJoining, te_joining, te_hidden | Joining defaults to 1. Predicates have no state. |
| runs_glyph_equal | te_runs_glyph_equal | Borrow two glyph lists and compare raw words. |
| Edges, isolated, isolated_steps, collect_request | TeEdges, te_isolated_steps | One isolated job owns its stage, target, virtual text, source map, retry and projection. The provider owns pending work. |
| IsolatedShape::step, empty_run | TeItemizeShape, TeShapeWait, TeItemizeShapeStore, te_isolated_steps, te_empty_run | The caller drives a job by a single transition or to completion. Only a successful terminal return publishes glyphs. |
| SafeBits::{AllUnsafe, AllSafe, Inline, Heap}, is_safe | TeRunSafety, TeSafetyWord, te_pack_safe, te_safety_at, te_bit_safe | The cache owns safety words. AllSafe has no upper index bound. |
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
The lead joins storage.lsrk and the native owners via native.txt.
TeItemizeParagraph owns the slots, mapped source pairs, item and atomic
records, levels, box stack, context IDs and indexed runs. Each request
retains a ticket through completion or cancellation. TeSchedule saves
a pending checkpoint until a single resume. The storage module appends
private spans to K arenas, rolls back a failed append and publishes a
single TeItemization. Cache and isolated jobs keep local cursors while
the caller lends slices. On the native path TeItemizeBuffer in buffer.lsrk
owns the retained glyph arena. It exposes the rows only after publication.
Dropping the host session releases that arena, including after cancellation.

TeItemizeShapeStore binds each asynchronous callback to one ticket.
Repeated polls keep that ticket. K accepts one reply and permits a single
retry. The same owner type builds a safety row for a cached run. The
adapter takes the published words as a typed SafeBits value. A query
borrows the immutable value and K reads at most one heap word.

The Rust boundary supplies typed slices and owns the Rust-visible Vec,
Box and optional fields. It maps layout handles and flags, polls the
Shaper, drives checkpoints and converts returned spans. Group tests use
the stock upstream flow, bidi, Work and Parts implementations. In the
combined build the producers and work hooks come from the lead and other
groups. The Rust suite exercises the slice interface and the generated
native owner. The arena publication interface has its own K tests.

## Reproduction

Use an absolute CARGO_TARGET_DIR and the tools from the shared environment.
Set RUST_TREE to the pinned Exact3 root. The check writes every working
file under `$CARGO_TARGET_DIR/itemize` or `$ENGINE_SCRATCH/itemize` when
the latter root is supplied. The checked-in evidence is a snapshot.

- `./check.sh` runs the stock recorders, verifies the committed vectors,
  replays them on three builds and wasm32, checks Lean, tests the native
  owner and compares the linked packages. It also checks the actual
  compiler identity, the newest published base snapshot and the hashes
  of the existing mutation results. Inspect the new evidence.json in
  the output directory.
- `./check.sh k` builds and tests K without the Rust checkout. This
  runs the same K replay on the committed vectors and builds the owner.
- `./check.sh sweep` reuses unchanged results. To sample a changed owner,
  name its file, for example `./check.sh sweep paragraph.lsrk`.
  The check validates the joined K program and observer hashes.
  The command writes the replacement sample and manifest to scratch.
- `./check.sh bench` writes six measured pairs to bench.json in scratch.

The generated comparison calls the unmodified stock logic and then the
linked implementation on the same million seeded inputs. It compares
each answer and reports the first mismatch. Each binding has two controls.
One skips the entry and checks for a missing native return even when
the stock executable supplies the answer. The other replaces a successful
K result with a binding error. Cancellation in Drop never unwinds.
A NaN glyph input is invalid. The glyph equality predicate compares
input bit patterns, including signed zeros and NaN payloads, just as
Rust uses to_bits. No computed NaN result is compared by payload.

The group has 1,309 K implementation lines. Scaffolding consists of
465 lines of Rust adapter fragments, 992 lines of Rust probes, tests and
benchmark code, 984 lines of Python including staging and inline adapter
edits, 559 K test lines and 17 shell lines. These counts exclude generated
bindings and the shared engine harness. None count toward ported lines.
