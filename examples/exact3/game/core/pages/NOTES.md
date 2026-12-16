# Joining pages

Append [join](join) after the base prelude in GROUPS.tsv order. The
group uses the existing gd_hasher, gd_hash_bytes, gd_finish and gd_fnv1a.
The shared bindings and their remaining requirements are listed below.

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

The Pages build now joins shared/blockbind.lsrk and shared/pagehash.lsrk
through the lead's internal projection. Please add the following.

* For paged.rs, gc_bound_put and gc_bound_take need a metered reply
  with the actual actions, copied width, retired pages, rows and
  spine visits from both path edits. We currently sample the path in
  gc_pages_loan_work. Please supply an edit window for repeated hints,
  plus a versioned game-value binding for tag 4 that owns handle reuse
  and can lend stable typed fields to readers while a sibling grows.
  The Rust adapter still backs those handles and materializes borrowed
  references outside the arena.
* For paged.rs, gc_pagehash_call kind 1 needs an overload on a live
  GcBoundTable plus its key directory. It currently takes the packed
  numeric GcPagedMap. The overlay round trips the signed map through
  Data and gc_paged_map_decode. Kind 2 needs a Store leaf walk with
  the original Work charges. The current vector callback takes one
  contiguous slice. Provide a resource registration token for each
  concrete callback including Marks over [i32; 2] and Mark, and
  accessors for those private fields. Other game callbacks remain
  open. The overlay binds the four known kinds by their named game
  types and keeps one GcPageHash per ordinary resource slot.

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

The earlier records.lsrk mismatch was addressed by the lead in
the 9103dc16d5 integration notes.

The paired ticket owner and GcOrdProbe now drive paged_index.rs.
The same owner serves paged.rs and range cursors. For both rows,
please add these remaining interfaces.

* gc_ticket_commit returns code 2 for either pool. Include independent
  directory and binding growth requirements, so a full directory
  does not force doubling the 64-row backing. Include the changed
  ticket id in the result for a new opaque binding.
* gc_ticket_key returns a copy. A tag 4 word still needs game-owned
  storage and a version-stable reference for first_key and iter.
  Supply a registered key loan that can span an edit of a different
  root, with its release tied to the borrowing root. The numeric
  path currently materializes Rust references on demand too.
* The registered Labelled operation and numeric comparison now run in
  K. gc_ord_begin and gc_ord_resume preserve direction and the query.
  The open Ord case still needs a named game comparator, including
  its side effects and unwinding. A callback registry must also
  distinguish custom Eq and PartialOrd from Ord for stream operations.

The parent provider check now passes. The parent build stops at
`Stale sweep for actions: ['compiler-pair']` in oracle/shared_sweep.py.
Please refresh or scope the shared/actions.lsrk sweep receipt for the
current compiler and checker pair. Pages does not own that receipt.

At 64,000 initial entries the linked retained-map trial now allocates
131,102 bytes per edit versus 6,671 for stock. Please provide sparse
physical-leaf extents for gc_bound_reserve, including a reusable extent
id returned on detach and final release. Reserving width rows for
every descriptor, spare page and internal branch is costly with a
512-row binding. Keep physical page identity for retained readers.
