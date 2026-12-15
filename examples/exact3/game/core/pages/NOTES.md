# Joining pages

Append [join](join) after the base prelude in GROUPS.tsv order. The
group uses the existing gd_hasher, gd_hash_bytes, gd_finish and gd_fnv1a.
No shared declaration changes are needed.

For a numeric map use gc_pages_create with a zeroed word pool, then
gc_pages_fork to retain a version and gc_pages_drop to release it.
A GcPagedMap value alone does not acquire a reference. Lend the same
pool on each call. Grow only between calls, preserving its prefix.
Treat paths as private temporary values. No reader path may outlive
its loan. The canonical layout codes are 0 for u32, 1 for biased i32
and 2 for index followed by generation. Use a separate root per layout.

For typed rows gc_pages_blocks_new takes the concrete size. Use the
same word loan and gc_paged_map_clone to keep a version. The typed
root stores its width in descriptor word six. Do not use directory
ticket allocation on that root. Keep one typed binding per block,
retaining them at clone. A write reply of 4 requests extra pool pages
before retry. A reply of 2 adds a new binding, 3 copies one binding
and 1 reuses it exclusively. On a tail take consume the cell before
dropping any binding named by trim. Pass 23 zeroed u32 cells for the
paired walk. Kind 2 is the final leaf and kind 0 is the end without
a leaf. Pass 53 zeroed u64 cells to include child edge visits in the
hash walk. gc_pages_blocks_drop returns the number of retired nodes.

The typed and numeric streams pass live row counts to gc_pages_hint_live.
A numeric guard starts at the leaf base. The typed loan starts at the
first valid hint. An out-of-window hint closes the guard and retries
through the directory. The two drivers use the same K command protocol.

## For the lead

No shared declaration request. The local retained tree for typed game
loans is in blocks.lsrk, with the existing word pool. Consolidate the
typed storage contract with Store when its retained owner lands.

The merge at 49a000de2 includes the corrected Tree callers and the
lead's coverage change. All thirteen Pages paths now belong only to
pages/coverage.csv. The receipt writer checks this against the parent
and each sibling. K uses the shared Data sources in base/join directly.

The standalone Store projection now uses --symbol-prefix gc_projection_
and matching generated bindings. The check compares the two archives
with nm and stops on a Cargo link failure. The production join is
unchanged. The adapter's paging filter checks successful K returns and
the release clients reject a stock answer with no K execution.

Both profiles still propagate full suite failures. Keep the original
registration test and column audit. Run bash oracle/reference.sh to
check the column result on stock Rust. The open typed key and payload
backing remain Rust. K allocates the directory and row pages and
selects the slot or block to bind.


The group has no private base snapshot in STALE-BASE.tsv. Shared
vendor/game/data/{text,digest}.lsrk come through the lead's base/join.
Please keep the two shared dependencies in sync at the core level.
The Pages receipt now prefers K_PIN to a machine-wide compiler-pin.
The parent check still reads the machine file first in pin(). Please
prefer K_PIN there too when running a historical binary.

At debdcaeed the two archives had 110 and 10 disjoint global
definitions on macOS arm64. Both linked profiles ran with the
separate projection prefix. All 56 assigned development cases and
24 release cases passed. Both profiles of exact-game-physics-kinematic
also passed. The combined 189-source build verified for native64 and
Wasm32. The remaining suite failures are documented in REPORT.md.
