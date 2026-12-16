# Session group

Stage the modules in order, with the unmodified shared schema and base
helpers available as siblings. Each observation records Path IDs in the
workspace's component ordering. The parent resumes with the child's
returned end index, even after an ordinary refusal. On a short loan grow
the backing before retrying the record operation. A trap invalidates it.

## For the lead

For session.rs the shared call now holds policy, watch, cache and design
state across callbacks. The stage 10 and 11 driver selects read, mapped
output and error limits for compile_path and compile_path_all. Please
supply typed producer leases for Plan, SourceMap, CompileError fields,
graph tails, symbol results and the FnOnce publish callback. The current
CliCompileCall has no admission, target, profile, provenance or capture
argument for collection and build. The map producer returns already
ranked warnings. I need the unsorted warnings, ranks and syntax-failure
bit at that boundary. CliOverlay stores path IDs and has no byte arena
or iterator for resolve.rs. The extra view still needs a map loan.
The session binds its retained cell in K and revalidates the current
CliKept on every read. retained_mut returns &mut Option<Kept> and
permits replacement or take beyond any K call. To move the cell itself
we need a host loan that aliases that exact Rust Option for the
returned lifetime, with writeback on release. CliKept contains only
handles. It cannot provide a Rust Option layout or a drop hook.

For retained.rs the staged Kept carries the frozen CliKept returned
by cli_kept_save. cli_kept_reuse returns the three payload handles
after Forma parses. The session advances a generation past both its
cursor and any incoming loan before each save attempt, including
after edits. The owner modules are staged unchanged. cli_kept_checked
checks a sealed header against a single authored root. The adapter
can tell whether Checked.file borrows the same File. This is an
identity loan only. The Rust producers at lowered.rs:735–894 supply
neither the parsed rows and edges nor an existing sealed check header.

Please export the full authored and cleared CsAstLease backings from
the parser, including NameSpans.expressions, collections and vnext
(private at contract/syntax/src/ast.rs:35–37), and the checker's sealed
CtFileLease backing for that generation. Then we can compare actual
cleared trees in K and reject stale producer results at the join.
We also need typed loans with clone and release for Strings, Types
(including the Debug projection), Expanded and DesignScan, a Forma
parse completion and LowerCapture fields for publication. CliKept
offers IDs alone. Rust still owns those objects and comparisons.
At cursor 4294967294 cli_next_check now renews to 1, or to 2 when the
session cursor or the offered loan is 1. Each check releases its
private header before it returns, so only those two generations can be
live at the next transfer (ownership.lsrk tests both orders). This
assumes no other holder keeps an older generation alive. Please confirm
that the shared checked owner never retains a header across a save, or
supply a retirement count so the renewal can be proved.

For cache.rs the 2048-slot table must pair its upper 1024 slots with
the active FileLoad on every call. Two loads can overlap, keep different
evictions and survive SessionCache.clear(). A single persistent upper
half yields the wrong File and can unwrap an empty slot. See oracle/loads.rs.
The adapter lends just the selected live and private spill handles to
cli_cache_apply. Please supply a persistent arena loan across ABI calls,
a separate per-load spill arena, plus retain, clone, remap and release
hooks for File, FileRefSummary, Design and Arc<str>. The numeric handles
in CliCacheValue cannot yet own these objects. On this boundary reserving
the arena for every transfer adds work even on hits.

For cx.rs, the exact change that would retire the Rust BTreeMap is as
follows. The session already keeps its overlays in K as sorted pairs of
CliRange rows over one byte loan, described by a CliStore (all three
types are in shared.lsrk). session/overlays.lsrk exports
cli_overlay_get(s, rows, bytes, raw, key) -> CliRange,
cli_overlay_put(edit s, edit rows, edit bytes, raw, key, text) and
cli_overlay_snapshot(s, rows, bytes, edit dst, edit buf) -> CliStore.
(1) Give paths/overlay_lookup.lsrk a second entry,
cli_overlay_lookup_store(s: CliStore, rows: Slice[CliRange], bytes:
Slice[u8], candidate, root: Slice[u8], bounded: bool) -> i64. It walks
the even rows of the store instead of rebuilding an arena from
(ends, keys). The paths adapter then lends the session's store, rows
and bytes in place of `&BTreeMap`. (2) In edits.rs replace the insert
at 691–695 with cli_overlay_put, and the restore at 850–858 with a
cli_overlay_snapshot taken before the insert. (3) Then CompileCx can
hold the store and views.rs::pairs() and keys conversion disappear.
Until (1) and (2) land, cx.rs stays partial on those 20 lines.

For cx.rs the shared empty context, replay, design lookup, verification,
bulk replacement and overlay lookup now operate on borrowed values.
ResolveInputs at resolve.rs:169 and edits.rs:691–695,850–858 still expect
a mutable Rust BTreeMap. Please supply a common read and update interface
for these callers. The actual read completions and total_read_bytes writes
are in workspace_policy.rs outside the session group. Connect the shared
request and charge calls there. The K tests cover success, overrun and
repeated completion, but the SDK still writes the budget in Rust.

## Call interface

Read the modules in `order`. Hoist imports once when joining groups,
using shared.lsrk once. `cli_session_request` reserves the next sequence
on an idle CliRequest. Its handle is a pinned argument tuple. Use cli_scope_open and cli_scope_finish
for the fresh context and reply. Flags 0 and 1 select the
mapped, editor or development option for the appropriate call, and bit
1 enables warning capture for op 24. For 25, bits 0 through 3 select
admission, diagnostic source capture, non-Android lowering and explicit
ported target. For 31, flags 0, 1 and 2 select View, Refusal and retention.
The caller retains the original overlay loan. Op 34 flag 1 reads the
staged prefix of req.length pairs. Release staging on every exit.

Return a matching CliCompletion. errno carries 0 for a result, 1 for a
refusal or 5 for cancellation. result is the corresponding pinned row
except on cancellation. Stale completions leave the request pending.
A full graph request yields a tail call only on successful base load.
The callback interface is ready for the driver join. The adapter still
calls Rust for the driver, graph, symbols, publication and edit passes.

## Paths and cache loans

For raw paths, pass cli_session_observe_paths a blob and N+1 monotone
offsets, then consume the returned prefix of path IDs. For IDs already
in Unix component order, pass an empty offset loan. Paths in different
nested frames must refer to the same pinned table for the outer finish.
Stage the paths group's root.lsrk beside shared.lsrk. cli_cx_key_step
drives canonicalization (1), symlink metadata (2), canonical parent (3)
and is_dir (4). Preserve the parent reply across the last request. The
join test independently checks cli_missing from the paths group.

Keep one private 7-word stats block and three zeroed u64 tables per
session. Reserve 9 + 6 × 2048 words for files, 9 + 6 × 1024 each for
designs and data. Traversals may overlap. A pending miss
(0xffffffff) requires cli_file_complete for files or
cli_session_cache_complete for designs, even on parse failure. 0xfffffffe means invalid UTF-8 and 0xfffffffd means a conflict
or short loan. Other results select the destination in bits 0–11, a
one-based swap index in bits 12–23 and spill release in bit 24. Retire
all remaining spill holds when the traversal ends.

Use cli_cache_start for each file traversal. Lend cli_file_probe a
private zeroed array of 6,146 words and byte storage alongside this
load's own spill leases. Keep these loans alive even across cache clear.
Each probe needs saved[1] plus the live path pool length in bytes for
worst-case eviction. Bind the matching loans at cli_file_complete.
Pass data to cli_cache_acquire for immediate publication. Pass a completed action to cli_cache_transfer
to decode its slot, swap, retirement and fresh data flags. The low-level
ID operations remain available for paths interned by a caller.
Lend one packed pool per table and zeroed offsets for each possible
row plus a pending ID and an endpoint (2,050 for files, 1,026 for
data). On 0xfffffffb grow just the byte loan and retry. Eviction copies a path into load-private bytes.
No borrow escapes the call. Recycle the pool and offsets together on
clear. While a key is pending the table refuses a second allocation.

Stage overlay_rows.lsrk unchanged beside shared.lsrk. The entry imports
cli_overlay_open_pair. Each overlay is a path/text pair of CliRanges in
one packed byte loan. Keep store, row and byte loans private together.
On status 2, value is the requested row capacity and remaining the byte
capacity. Neither live prefix has changed. Discard partial bulk staging
and retry the entire batch on fresh storage. Observation frames must close in
reverse order. Copy returned paths before reusing the outermost loan.
