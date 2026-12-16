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

For retained.rs the shared arena now controls consumption, save,
stale witnesses, paths and publication. Supply durable Kept leases for
cleared syntax File, Strings, Types, Expanded and DesignScan. Each
CliKept row currently indexes one borrowed object. Structural equality,
the Debug projection of Types, readout of LowerCapture and the backing
objects still live in Rust. A mutable public Option cannot be rebased to
the short arena without a return hook.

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
