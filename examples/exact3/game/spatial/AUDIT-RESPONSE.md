# Independent audit response for spatial

## Round 3 on compiler update 7

The reviewer confirmed the existing rows and four independent graph
mutations. The Linux review stopped at the Wasm link. These are the
changes and checks for the missing evidence.

| Finding | Change and permanent check |
|---|---|
| R3-1 | `oracle/turn.sh` requires the linked rlib in `release.args` and a unique locked version of libm 0.2.16. This avoids resolving unrelated offline packages. |
| R3-2 and R13 | The complete `vendor/data/types.lsrk` now equals game/data, including `GDReader.absolute`. The join reads it indirectly through `oracle/base.py`, which extracts only `GDSip`. Both shared base files are compared to the latest published snapshot before either build. |
| R3-3 | If no standalone wasm-ld exists, the launcher adds the pinned Rust toolchain's linker driver directory. Both Wasm checks stay mandatory. `oracle/disabled_live.sh` replaces the contact-order call with the comparator extracted from the stock query source in a temporary tree. The original brute-scan case then passes with this entry disabled, so the required failure is absent. The script restores the source. Evidence requires both the normal failed control and the substituted positive run. |
| S1–S4 | `oracle/graph_store.sh` keeps the corner-order, least-common-cell, coarse-chain and result-credit witnesses. The trace includes face contacts, generation changes and removals. |
| R9 | The roster is generated from the adapter calls and checked against the committed list. Positive test traces drive one disabled binding at a time. Private grid functions run in copies of the stock and integrated crates. The printed digest is checked against the stock binary. These controls are separate from the original test counts. |
| R12 | Status 5 now requests migration to `pages.lsrk`. The host supplies page storage and individual contiguous neighbor loans. K selects the page and slot, copies active records, tests retention and intersections, edits both edge lists and produces ordered hits per page. There is no global result or adjacency slice in this path. |

The migration check forces a packed resize after two slots. It compares
the complete public graph trace to Rust, repeats diagnostics, exercises
sparse keys through u32::MAX and disables the page scanner. This tests
the transition without allocating 306,783,378 rows. A page holds up to
65,536 entries. Each entity can have at most 2³²−1 other neighbors.
After migration queries scan allocated rows, so performance at the
physical memory limit is unmeasured. Cloning the paged storage is a
host copy of K's numeric buffers.

The first page sweep exposed missing single-axis margin, same-generation
refit and one-sided overflow cases. Both page tests now pass in all
three modes. The [repeat sweep](oracle/sweeps/pages.tsv) refused all
40 mutations at the fast stage. The [manifest](oracle/sweeps/inputs.json)
pins the join, script, vectors, vendor files and compiler.

The live index now calls `game_space_project` for typed rows, including
extent checks, missing layers and offset selection. A sixth default-return
control disables this call. The in-box ordering check uses K's box
intersection predicate. Engine revision enumeration, job dispatch and
typed callbacks remain partial.


## Closed audit round on compiler update 5

**R2-1. Runtime evidence.** The new music and spatial checks use fresh
git archives on Darwin arm64 with the Update 5 compiler and Lean checker.
The normal Rust tests and the steering dependent run before the separate
adapter driver. The disabled-entry run still has to fail with an actual
binding marker. The additional graph driver checks a real World, matched
panic payloads and full-width identifiers. A direct Linux rerun remains
unavailable here.

**R2-2. Large indices.** A new K test first observed status 5 for the
largest u32 index. Each public ID now selects a bucket in a sparse
directory. The bucket links and free list store offsets into a loan of
fourteen-word rows. Adjacency and query results retain public IDs and
generations. Growth rebuilds the lookup chains without moving cell
references. The portable capacity limit applies to actual storage words.
There is no cutoff on the numeric value of an ID.

The K regression covers both sides of the old cutoff, u32::MAX, slot
reuse and a collision chain. The public adapter test adds 45 entities
with deliberately colliding keys. It checks both directions of every
edge, visits more results than fit in the stack buffer, clones the graph,
removes the copy's leaves and verifies the original. The slot-as-ID
mutation fails `test_space_sparse_graph_ids`. The largest-ID stress case
is adapter-only. Running it against the dense Rust implementation would
require at least 96 GiB of vector headers.

**R2-3. Refusal messages.** On stock Rust the seven-case diagnostic
driver passed. Before the fix the adapter produced a generic assertion
for five inputs. K now chooses the first nonfinite corner in min, max
order before testing the axes. The adapter maps the status to the same
panic macro and Vec3 debug formatting the host uses. The release driver
and the integrated driver run [the same test](oracle/graph_edges.rs).
A separate build with exact_delivery_refusals also matched the short
messages. Changing the maximum refusal to the minimum refusal fails
`test_space_graph_corner_order`.

**R2-4. World access.** The reference view reads the index. The adapter
continues to accept the World borrow without consulting it.

**Other checks.** Both vendored base files still equal snapshot 006.
The fresh full-lattice replay compares the 200 requests for each test
in selection.rs, including ExactEach. It uses the regular single-run
layout and is credited at rung 2. General packed callbacks, revision
history and engine state remain partial. [Coverage](coverage.csv) and
[run evidence](evidence.json) give the scope of each claim.

## Second review on compiler 9d7587d8

| Finding | Change and check |
|---|---|
| S-1 | The geometry driver compared 300,000 placements and 100,000 query and grid inputs on Darwin arm64 with zero sign differences. The K slab test explicitly selects arm64, x86-64 and Wasm tie rules. A new walk test checks negative zero at the padded exit. Linux x86-64 integration remains unconfirmed on this machine. |
| S-2 | The entire primary suite runs again with every K entry disabled. A case counts only when the same test first passed normally and then failed with its binding marker. Of 188 passes, 108 spatial and 27 steering cases met that test. The 53 other cases, 13 secondary runs and two ignored tests are excluded. The existing default-return graph control remains. |
| S-3 | The live adapters now use K key equality to group nearest requests and decide when a dispatched job must read another cell. Cell table and membership traces check placement, recycling, spare capacity and exact costs. Rust owns the loans, callbacks and index counter accumulation. The latter is part of the partial index and query work. |
| S-4 | The graph tests run 256 generation replacements and erasures with eight edge words, assert both neighbor counts and return to one live grid link after each erase. The row, link, hit and edge buffers are fixed. The separate `bash oracle/churn.sh` measurement found zero warm allocations and zero retained bytes after drop on both the stock and integrated paths over 10,000 cycles. It covers the test thread’s Rust allocations. |
| S-5 | The new seed 3 sample includes the implementation modules and the four selected base functions. The repository check and platform limits are recorded in the lane report. The earlier samples are retained in research.md. |
| S-6 | Both direct containment and the retained-envelope update now reject B2. B5 fails at room equality in the K front suite. B7 fails on the first 2⁶³ stretch case. The original checks for B3, B4 and B6 remain. |

### Boundary and storage controls

The face test covers all six planes at equality and one binary32 step
inside and outside. The graph test keeps an existing envelope when the
replacement shares its lower y face. Recomputing the margin would link a
distant neighbor. The mutation must fail both checks. The separate
storage tests inject a refused query at the callee and zero far-distance
credit. Their callers must return storage error 9 without publishing a
request. Disabling either propagation guard fails its named test.

The check compares both vendored base files with the newest numbered
snapshot, currently 006. The Wasm build includes a recorded Rust query
batch using dynamic arenas. Its output words and publication count are
checked by Node and by all three native test paths. The standalone
survey digest still takes recorded input. The earlier allocation and
Pilot fuel diagnostics are historical.

## F1. Slab ties and the sign of zero

The reviewer used a box from (−1, −1, −1) to (1, 1, 1), origin and
direction (1, 0, 0) and maximum distance −0. The new regression first
failed on all three arms with code 1, leaving 22 of 23 cases passing.
The x86-64 case expected +0 and got −0. The native arm64 result for the
same maximum is −0.

The adapter now tells `game_space_host_clip` the compilation target.
K selects the right operand on tied exits for x86-64 and Wasm and
preserves the negative zero for arm64. `test_space_slab_signed_zero`
exercises both policies on any host. The original Rust comparison in
`oracle/geometry.rs` includes the reported input, tied faces and the
original 100,000 generated cases. The comparison keeps the zero sign and
treats NaNs by class. Linux x86-64 remains a cross-host confirmation.

## F6. Math comparison

The joined math source is the game/math turn implementation with its
original types and license. `oracle/turn.sh` verifies libm 0.2.16 and
links the Cargo-reported artifact. The seeded driver checks both signs,
subnormals, reduction thresholds, infinities and NaNs along with one
million generated bit patterns. The log distinguishes libm mismatches
from platform deviations for each function. The existing square-root
comparison runs separately.

## F7. Persistent overlap graph

K stores cell size and coarse threshold, hashes every occupied fine
cell, keeps oversized envelopes on a coarse chain, and recycles removed
memberships. A row that spans multiple cells contributes once at the
lowest common cell. K orders hits by identity before handing them to
the callback. A coarse request or a span larger than the directory and
all rows combined uses a scan. A query can span 65,535 by 65,537 cells
without overflowing the loop that visits coarse entries.

Adjacency growth now releases the old segment into a size-class list.
K simulates all grants before changing either end of an edge. Short
loans request the required capacity and leave the published graph
intact. The adapter lends vectors, retries capacity requests, translates
panic statuses and calls the visitor. Portable slice lengths fit u32.

The persistent replay compares the stock update, query, removal and
neighbor trace. The loan checks cover exact credit, retries, generation
replacement and overflow. The reuse check establishes that a local miss
examines no distant rows, a coarse row remains visible, a freed segment
is reused without extending the edge buffer, and a two-cell hit appears
once. The full-width test covers the largest u32 cell count. The
integrated graph driver compares the actual capture file byte for byte.

## F8. Dependency snapshots

The game/data text, digest and type sources are from the tree recorded
in `vendor/data/snapshot`. The shared text and number definitions are
from base snapshot 006. The build selects only the needed declarations
from committed K. Standalone builds have no dependency on a Rust tree or
a sibling port. The example, digest, script and boundary checks all use
these sources.

## Additional controls

* R9. Every generated binding in the scratch adapter can return early
  when `PORT_SKIP_K` is set. The graph control must fail its runtime
  test and report the skipped initialization call. An unrelated build
  failure cannot satisfy this check.
* R10. No adapter uses a serialization derive. Rust still owns ECS
  access, revision history and reverse spots, out-of-grid ordinal
  fallback, query callbacks, timing and console output. The coverage
  table records the limits of the live index and query ports.
* R11. The generator tests one million byte strings each for UTF-8,
  text search and the public reading formatter. It includes invalid
  encodings, partial scalars, empty patterns, missing cells, control
  characters, full and short destinations and extreme binary64 values.
  Valid formatted lines use the unchanged Rust fixture and formatter.
  K's internal decimal reader accepts the grammar of that fixed fixture.
* R12. Logged counts distinguish stock tests, secondary drivers, duplicate
  controls, ignored tests and generated refusals. Mutation samples and
  the permanent controls are reported separately. The portable batch
  reports numeric errors. Full engine fault messages and the public
  delivery lifecycle remain partial.

## Earlier verification on compiler update 3

The clean archive at `c0d97dae4` passed both the full and Rust-free
builds on Darwin arm64. SHA-256 manifests of the source directory agreed
before and after. The run passed 682 three-arm cases, 227 Wasm checks
and 201 integration tests, with two upstream steering tests ignored.
All 52 deliberate mutations were rejected. The separate seed 2 results,
including the targeted replays and two equivalent edits, are in
[research.md](research.md) and [the ledger](mutation-survivors.tsv).

The geometry driver reported zero sign differences. Both trigonometric
functions matched libm for 1,000,014 inputs each. The platform library
differed 59 times for sine and 105 times for cosine by at most one ULP.
All 400,000 square roots matched both references.

Of 38 files, eight are complete and eight replayed at rung 3. The 22
partial rows include two with integrated subsets, thirteen at rung 2
and seven at rung 1. The [coverage table](coverage.csv) describes the
remaining host work and evidence needed per file.
