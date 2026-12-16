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
same word loan and gc_paged_map_clone for public handles. A private
pool with unique live owners and no escaped handles may instead use
gc_pages_clone_loan to roll over its serial. Keep the two kinds of
pool disjoint. The typed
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

Use GcPagesCell from cells.lsrk for both map fields and ticket keys.
Tag 0 is vacant. Tags 1 through 3 are u32, i32 and f32, tag 4 is an
open game loan and tag 5 reports refusal. A vacant ticket's word is
the next one-based free link. Use gc_pages_key_position to locate a
ticket. After gc_pages_binding, pass that cell by edit to
gc_pages_rebind. It updates the cell and free list together. The standalone oracle/cell_graph.lsrk imports
the public record and operations from a sibling copy of cells.lsrk.
The flat production join includes the definition once.

## For the lead

No shared declaration request. The open SEAMS.tsv entries still
apply to these files. K owns scalar columns and their addresses,
numeric ticket ordering and links. The game supplies custom Ord,
Data and callback bodies. Rust still keeps backing chunks alive and
lends fields of arbitrary game types. The two minimal probes are in
repro/. Store reexports still use a separate projection.

The parent and sibling ledgers have no duplicate Pages rows. Shared
Data sources come from base/join. The group has no private copy in
STALE-BASE.tsv. The parent and group checks now accept K_PIN.
The projection uses gc_projection_ and generated bindings. The check compares the two
archives for overlapping global definitions on macOS arm64.
A missing required return, a stock trace or a Cargo link failure
fails the check.

The lead resolved the earlier autosave waiting path. No new shared
type request. gc_pages_open_turn and gc_pages_next_turn publish the
poison flag before the host handles the request.

Both original suite failures remain visible. The Pages gate compares
the exact stock and linked outcomes separately in each profile. A
matching failure set passes differential comparison while the full
suite status stays red. Keep the registration and column checks.
The lead traced the release counters to game/store/src/column/codec.rs.
Run bash oracle/reference.sh for the isolated stock column audit.
See REPORT.md for counts and AUDIT-RESPONSE.md for the memory debt.

At aa4e82d684 the parent check.sh build stops in oracle/providers.py
because core/shared/records.lsrk ends at line 122 and Game Data now
has 49 more lines, starting with GdsSort and GdsOrder. Please sync
that provider and check the remaining shared modules with the lead's
provider script. Pages uses the current base/join and holds no copy
of records.lsrk. The three shared base files matched snapshot 007.
