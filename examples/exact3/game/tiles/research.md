# Tiles experiment

## Scope and evidence

[Coverage](coverage.csv) uses the brief's physical Rust line counts.
A rung measures the evidence for the stated portion. A partial file
can contain both a checked kernel and substantial remaining Rust work.
I kept native-only test rows at rung 1. They exercise verified K in a
real game, but the differential harness does not capture every input of
those scenarios as a three-arm vector. Nothing reaches rung 3.

The release harness harvests records from the shipping crate. Inputs
include the actual 64 by 24 level, layer test coordinates, the one-way
threshold and both neighbouring doubles, non-BMP text, CRLF, both signed
limits, very small and very large ray directions and deterministic random
edits and sweeps. The debug harness gets candidate counts directly from
the engine. The fixture example supplies the pinned world digest.
The 85 generated tests include 52 contact cases comparing the hit cell,
exactness and every published float bit. Seventeen additional K checks
cover callback yields, capacities, invalid internal inputs, identity,
storage lifetimes and other private state. See [evidence](evidence.json).

The debug oracle reports 912 cells and 52 chunk resolutions for a diagonal
of length 128, and 7,184 and 388 at length 1,024. The deliberately full
scan of length 128 visits 17,424 and 780. The K replay matches all three,
the stationary query and a negative diagonal. The whole Rust fixture also
loads the stopping save and checks position. Native contact tests include
characters, sensors, far coordinates and an allocation counter.

## Data ownership and dependencies

The implementation uses unchanged UTF-8 helpers from base snapshot 004.
The K text reader checks scalar validity, extent, row width and spelling
in Rust error order. Pulling the length conversion into gt_extent allowed
boundary tests without allocating two gigabytes. The overlay still uses
a vector for the parsed triples, the retained row storage and the legend
pairs. The Rust map remains authoritative for the public borrowed
PagedMap, schema, cached digest, saved pages and page probe accounting.

The local sorted inline chunk directory replaces the unavailable
specialization for signed pair keys and arrays of 64 cells. The core
pages port now in vendor implements numeric resources. It cannot provide
the Rust reference and retained row probes needed here. Insertion moves
the suffix and snapshot detachment may copy the whole buffer. This is a
cost risk relative to the engine's persistent map. No local fork of the
dependency's shared types is used.

The query kernel uses collide's wide, near, pair and placement modules.
Its cursor stores the clipped row, candidate position, best contact,
work counts and a 16-entry chunk cache. A scratch projection is required
because Placed fields are private and Touch is non-exhaustive. The host
retains the borrowed shape and dynamic sink across requests. A hit is
published only after advancing to the next candidate. Bounds, finite
checks, contact comparisons, one-way filtering and replacement choices
belong to K. The debug list fault still allocates a Rust Vec.

The picture producer reserves 4,099 i32 words per owner and scope. It
preflights the live count, recycles parts before allocation and issues
64 sprite commands for a changed chunk. Each payload association takes
four u64 words. The scratch accessor exposes all renderer, owner, slot,
generation and length bits to avoid aliasing after reuse. Rust still
owns the per-view dictionary, work counter, borrowed owner tokens and
renderer calls. The vendored 2D files provide encoding, kinds, font and
sorting kernels. They do not provide the live Sprites API. The renderer
and asset shelf must still operate on Rust resources. Asset catalogue,
image and hashing routines come from unchanged definitions in the
vendored asset and data files. The modules manifest lists the selected
definitions. The other vendored sources document the dependency surface
and are outside the certified join.

## Misses and authoring

A first slice tested only the crossing predicate. Subsequent mutation
passes exposed gaps in cursor bounds, refusal, horizontal one-way motion,
slot teardown, extension of an index and identity comparison. Those now
have checks. The regular fault pass runs three-arm tests on the affected
call graph and requires an actual failed test. Separately, kmutate
runs a native replay of the committed vectors. Its refusal count can
include compiler and runtime errors. Three accepted changes are equivalent
under their guards, recorded in [the ledger](mutation-survivors.tsv).
The fourth exceptional edit replaces the first text loop's strict bound
with an inclusive bound. At EOF the next cursor equals the current one.
The changed program timed out in both surveys. The timeout remains a
separate non-passing result.

Plain integer record imports cannot carry the nested collision records
or a borrowed directory, so the build joins the source in manifest
order. A nested two-pass planner failed Lean. A separate iteration
function let the checker prove the cutpoints. Before the final integration
I discarded an invalid scratch copy after an existing symlink blocked
refresh. The overlay now starts with a fresh game tree, checks the four
replacement files and unchanged tests, and checks linked K symbols.

The dependent cost test initially exposed a real regression. A direct
walk over K snapshots bypassed the engine's page counters. The failing
output was

```
one_tile_removed_after_a_load_costs_the_same_in_a_layer_eightfold_or_more_larger
assertion `left == right` failed: 1,024 cells
  left: [9, 1, 5, 0, 0]
 right: [9, 1, 5, 0, 17]
```

The adapter now requests sparse candidates from the retained engine map
and lets K compare the indicated rows. The dependent passes. This leaves
pruning in the engine and limits the ownership claim.

## Cost baseline

The named workload in [the paired samples](oracle/baseline.txt) alternates
Rust and K first across eleven repetitions. Both process 930,000 calls
and report 310,000 crossings each time. Median elapsed time was 2,194,644
ns in Rust and 4,146,899 ns through the native K ABI. The shared input
takes 2,232 bytes. Neither side allocates per crossing. These are noisy
shared-machine measurements including scalar ABI overhead. They give no
evidence of parity or integrated memory savings. The allocation tests
cover specific hot paths, not total storage. Keep shipping Rust.

## Integration result

The stock and adapter runs agreed on all 180 named outcomes. Each had
161 passes and 19 failures. The 4 allocation checks and 39 of 58 suite
tests passed. The rigid-source dependent passed 116 of 116 and
physics-sources passed both tests. The native formatted digest was
`0x6db0ca6627821aa9`. The two builds of picture_wait_wasm returned one
visible record each in both trees. The K request driver also passed
both waiting modes.

The 18 graphics failures precede readback. Two render-lens seeds catch
any panic and therefore give weak evidence on a host without a device.
The registration test refuses Bun 1.3.14 against the 1.4.5 pin.
[Stock](oracle/stock-failures.txt) and [adapter](oracle/adapter-failures.txt)
retain the error output. No test was filtered. The automated survey
and differential plus integration run were executed separately while
the default driver was being assembled. The evidence includes both.

## Compiler refresh and queries

The previous join passed the updated unknown-name check. No duplicated
declarations, variable eq_at needles, i64 slices, exported arenas or f32
literal arithmetic appeared in it. The largest arrays were in tests.
The wasm link now reserves a 1 MiB stack explicitly. The source join
checks for duplicate declarations before verifying. The merged collision
placement module required gd_copy and GD_NONE, diagnosed as LSR0102
on the first refreshed join. I selected those unchanged definitions
from the data dependency. The two f32 depth assignments now use a typed
local and a half-ULP cancellation test guards float rounding.

Queries use the base libm integral routines for floor and ceiling.
A Rust harness linked to libm 0.2.16 compares both neighbouring doubles
at eight cell boundaries. Both operations agreed with the Linux library
on all 24 inputs each. K now requests contact list capacity and writes
the eleven contact words, then reduces the list. The Rust sink only
lends capacity and reconstructs the selected hit. K selects the precise
pose, size or ray refusal before the engine formats it. The regenerated
suite passed 106 cases on each execution path.

## Editing shared layers

gt_prepare runs before the adapter asks Rc for unique storage. A no-op
or invalid flag therefore cannot detach a shared layer. K chooses the
requested length and insertion position together. gt_band decides the
rectangle cache size lazily. The text reader counts interior line feeds
and runs one bounded iteration per line, so the former EOF non-progress
loop no longer exists. Loading, saving and returning a borrowed engine map
remain the unresolved part of lib.rs.

## Picture selection

The stock and adapter suites both reached 57/58 via the existing Chromium
SwiftShader ICD, including every formerly blocked pixel test. The cached
Mesa ICD lacked libxcb and Wayland dependencies. The initial rerun with
that ICD gave the same 18 no-adapter failures. The new gt_sync controller
selects cells, frames or pending resolution from the kept mode and
completed work. It stops on a failed completion. A borrowed texture layer,
the generic projection of L to TileLayer and the sprite calls are host
operations. The private controller replay passed 21/21 checks.

## View ownership

The K scope table retains each full variable-length owner key alongside
its scope and view. Entity rows instead retain index and generation. A
failed reservation returns the required word and byte lengths without
publishing. Retirement compacts both prefixes and releases the matching
host snapshot by dense index. The same directory replaces the second
Rust map in report grouping. Exact comparisons preserve embedded zero
bytes and keys of different lengths. Rebuild accounting moved into K.
The 22 private tests include short storage, reallocation, duplicate
interning, view isolation, unscoped mode and removal from the middle.
A linear directory is a potential regression for many live owners.

## Picture example

The example supplies its instance name, camera, view, picture and resource
arguments from gt_stage. gt_start selects setup commands including the
two simulation callbacks. gt_arrival orders recording, transfer and
synchronization. The Rust driver reports failed setup or transfer back
to K. The private checks cover each success and failure transition and
short output buffers. The kernel suite passed 23/23 before integration.

## Canonical pages

A stock Rust probe encoded the borrowed map and verified that one
entry after the count uses 200 bytes. Its independently hashed bytes
equaled the map digest. The K specialization now writes the two signed
coordinates and each three-byte cell. On load it checks the next key
before requesting the cells, preserving the duplicate-key error even
for a truncated payload. The sum of keyed SipHash-1-3 entries is cached
per snapshot. First-difference selection uses the ordered K rows. A
Rust adapter still supplies the public typed borrow, the core page-probe
walk, data reflection and the diagnostic formatter. K controls storage
requests, admission and comparison. A cold digest rescans all entries,
where Rust can reuse unchanged subtrees. An additional Rust vector checks
the bytes of two chunks including negative keys and high tile bits.
The resulting 114 checks passed on all four execution paths.
