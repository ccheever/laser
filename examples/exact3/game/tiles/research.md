# Tiles experiment

## What the evidence supports

[Coverage](coverage.csv) records the six implementation and example files
at rung 2. The remaining 16 rows are native test files at rung 1. Fifteen
ran every case through the adapter. The registration check in suite.rs
fails on the host. A native game scenario does not supply a portable
three-arm transcript of every callback or pixel. No row reaches rung 3.

The release harness uses the unmodified crate. Its inputs include the
64 by 24 level, layer test coordinates, the one-way threshold and adjacent
doubles, non-BMP text, CRLF, both signed limits, extreme ray directions
and deterministic random edits and sweeps. The debug oracle measures work.
The 98 generated tests include 52 contact cases that compare the hit cell,
exactness and every published float bit. Another 40 K tests exercise
private states, invalid inputs, callbacks, retry, capacity and identity.
All 138 pass on optimized native, forced checks with ASan and UBSan, Pilot
and wasm32 under Node. The wasm32 replay covers K with recorded host data.
The full engine tests run natively.

The debug oracle reports 912 cells and 52 chunk resolutions for a diagonal
of length 128, and 7,184 and 388 at length 1,024. The deliberately full
scan of length 128 visits 17,424 and 780. The K replay matches all three,
the stationary query and a negative diagonal. The whole Rust fixture also
loads the stopping save and checks position.

## Data ownership and dependencies

The [manifest](modules) lists the joined sources and selected declarations.
At integration revision 49a000de2 all 61 vendored game files match
their sources byte for byte. The other 14 files match base snapshot 006
including the text helper, full libm group and license. The check uses
base/refresh.py to enforce the newest snapshot on every invocation.
Only the integral routines enter the join from libm. The refreshed
collision module retains its published default mixed-zero mask of 12.
The check compares the actual query outputs to stock Rust.
Unused 2D, render-core and core files document the available dependency
surface and stay outside the verified join. No shared types were forked.

### Layers and text

The local sorted chunk directory specializes signed pair keys and arrays
of 64 cells. The vendored core page implementation supports numeric
resources. The K text reader checks scalar validity, extent, row width
and spelling in Rust error order. A separate extent function tests the
limits without allocating two gigabytes. The overlay supplies storage
for the parsed triples, retained row prefix and legend pairs.

K decides the insertion point and capacity before requesting unique
Rc storage. A no-op or invalid flag leaves the snapshot shared. The
rectangle cursor requests band capacity lazily. Insertion moves the
suffix, and snapshot detachment may copy the whole buffer. This is a
cost risk relative to the engine's persistent map.

The stock Rust probe verified that one map entry after the count uses
200 bytes and its independently hashed bytes equal the map digest.
K writes both signed coordinates and each three-byte cell. On load it
checks the next key before requesting the cells. This preserves the
duplicate-key error even for a missing final payload. The sum of keyed
SipHash-1-3 entries is cached per snapshot. K selects the first differing
key. A cold digest rescans all entries where Rust can reuse unchanged
subtrees. A stock vector checks bytes from two chunks with negative keys
and high tile bits.

A rigid-source test exposed a real regression. A direct scan bypassed the
engine's probe counters. The initial result was

```
one_tile_removed_after_a_load_costs_the_same_in_a_layer_eightfold_or_more_larger
assertion `left == right` failed: 1,024 cells
  left: [9, 1, 5, 0, 0]
 right: [9, 1, 5, 0, 17]
```

The engine retains a typed map mirror for the public borrow. The first
adapter delegated candidate collection to PagedMap::changes. The audit
showed that it had already compared bytes before calling K. The current
adapter exposes unshared page keys. K detects changed physical slots,
orders and deduplicates candidates, compares canonical rows and returns
the probe count and output length. The mirror still costs storage.
K also supplies both values of a paged difference. Cell and Layer
payloads now use K codecs with handwritten engine schema metadata.
The host retains record framing and field location for schema changes.

The [generated comparison](AUDIT-RESPONSE.md#5-generated-differential-inputs)
checks at least one million inputs per decoder. This includes malformed
inputs and all raw flag values. The fixed vectors independently exercise
the last word of a newly inserted chunk and wrapping hash addition.

### Queries

K uses collide's wide, near, pair and placement modules. A cursor stores
the clipped row, candidate position, best contact, work counts and a
16-entry chunk cache. A scratch projection is required because Placed
fields are private and Touch is non-exhaustive. The host retains the
borrowed shape and dynamic sink across requests. K advances before
publishing a hit, selects refusal details, requests list capacity,
writes contact words and reduces the debug list. Rust allocates requested
storage and formats engine diagnostics.

K uses base libm for floor and ceiling. The Rust oracle uses libm 0.2.16
at eight cell boundaries and both neighbouring doubles. The Linux
platform operations agreed on all 24 inputs each with maximum difference
zero ULP. The K checks compare the raw bits with the Rust crate.

### Pictures and examples

A directory holds full variable-length instance keys, scopes and views.
Entity rows retain index and generation. An unsuccessful reservation
returns the required lengths without publishing. Retirement compacts
both prefixes and releases the host snapshot by dense index. Report
grouping uses the same directory. Lookup is linear in live owners.

Each live entry uses 4,099 slot words. K preflights the live count,
recycles parts before allocation and issues 64 sprite commands for a
changed chunk. Each payload association takes four u64 words. A scratch
accessor exposes renderer, owner, slot, generation and length bits to
prevent aliasing after reuse. K updates work counts and resolves the
order of cell writes, frame writes and pending synchronization. The
generic look projection, typed snapshots, asset shelf, sprite backend
and borrowed renderer layers remain external engine resources. The
vendored 2D modules lack the live Sprites API.

The audit exposed a signed-zero tie in report grouping. Both zero orders
failed before the fix. On this host the stock runtime selects the second
operand on equality. K now does the same. Vectors compare NaNs by class.

The example supplies instance, camera, view, picture and resource
arguments from K. K selects the setup commands, simulation callbacks,
recording, transfer and synchronization order. The driver reports
failed setup or transfer back to K. Asset catalogue, image and hashing
routines come from unchanged definitions in asset and data. Two stock
producer traces compare one and two synchronizations, two visible
tiles and their tint. Private tests cover failed transitions and short
output buffers. The standalone example has one visible tile.

## Compiler and testing friction

The previous join had no undefined calls, duplicate names, variable
eq_at needles, i64 slices, exported arenas or untyped f32 arithmetic.
The refreshed collision dependencies needed gd_copy and GD_NONE. The
first join raised LSR0102. Selecting the real data declarations fixed
it. The join now checks for duplicate names. A typed local supplies
the half-cell offset and a half-ULP cancellation test guards rounding.
The last listed-hit test passes all 720,896 words to gt_append.
That test alone needs 2,883,584 bytes. The wasm test link now reserves
a 4 MiB stack. This storage is exclusive to the replay.

Update 4 accepts the flat floating-point hit import in repro/hit.lsrk.
The shared collision records are nested and the directory uses borrowed
slices, so the build still joins declarations in manifest order.
A nested two-pass planner failed Lean. A separate iteration function let the checker prove the cutpoints. See [repro](repro/) for
the reduced storage, callback and import examples. The registration
example separately isolates the host version floor.

The first slice tested only the crossing predicate. Later mutations
exposed gaps in cursor bounds, horizontal one-way motion, slot teardown,
index growth and identity comparison. A former EOF mutant stalled the
text loop. Counting interior line feeds now bounds it. The refreshed
survey exposed missing checks for an undersized iterator, unequal
snapshot lengths and the independent byte and word limits of a scope.
All have dedicated tests and deliberate fault substitutions.

A new wire test initially passed the three arms but failed the wasm
Lean cutpoint check. Listing adjacent lengths explicitly kept the same
boundary cases and allowed the proof to pass.

Lean verified 197 functions. It approved 1,130 sites and retained 577
checks. There are 277 bounds checks, 266 arithmetic checks, 27 call
preconditions, four divisor checks and three slice checks. The new
co_tie site checks an integer conversion of the sign bit. The gt_rect
subtraction uses a strictly positive width after empty and inverted
rectangles return. Tests exercise right edges at 8, 0 and -8. The build
with both Rust tree variables unset produced identical joined K and ABI
bindings.

The second audit found missing tests at the last listed hit, an
exclusive chunk seam, a sprite's order key and an exact-fit text
separator. I reproduced each surviving edit before adding a regression.
All four then failed tests. The refreshed collision dependency also
contained the words `down and`. The old direction edit hit a numeric
comparison there, producing LSR0105. The runner correctly declined to
count that build failure. It now requires one unambiguous location
in a local tile declaration. The two identical flag guards in gt_set
and gt_prepare have separate edits and both fail tests.

All 111 deliberate faults failed a test, including all 18 from
the second audit. The automatic survey rejected 371 of 375 edits with
no timeout. Two edits compare already unequal words, one takes an earlier
return of the same value and one copies a slot word that is overwritten
before use. The raw survey exit includes all four survivors. The ledger
check passes.

The three-arm fault pass uses the affected call graph and requires an
actual failing test. The additional kmutate survey runs the committed
tests in a copy, first unchanged and then with each mutation using its
affected tests. A kmutate refusal can include a compile error or trap.
The [ledger](mutation-survivors.tsv) records the guard or later return
that makes each accepted edit equivalent. See [evidence](evidence.json)
for the per-file results and separate command statuses.

## Cost baseline

The [paired samples](oracle/baseline.txt) alternate which implementation
runs first across eleven repetitions. Both process 930,000 calls and
report 310,000 crossings each time. Median elapsed time was 4,188,349 ns
in Rust and 7,032,544 ns through the native K ABI. The shared input
takes 2,232 bytes. Neither side allocates per crossing. These shared-host
measurements include scalar ABI overhead. They give no evidence of
integrated speed or memory savings. The allocation tests cover particular
hot paths. Keep shipping Rust.

## Integration

Stock and scratch runs agree on 180 named outcomes, with 179 passes
and one failure each. The 4 allocation checks and 57 of 58 suite cases
pass. Rigid-source passes 116 of 116 and physics-sources passes both.
The native formatted digest is `0x6db0ca6627821aa9`. Both builds of
picture_wait_wasm returned one visible record in both trees. The K
request driver also passed both waiting modes.

The reviewer's offline registry lacked allocator-api2 0.2.22, which
Cargo needed to build the fixture as an example. The additional replay
and skip paths build libraries and link the fixture directly with rustc.
The fixture uses the package name in a component macro. The first direct
build failed until I supplied the same CARGO_PKG_NAME as Cargo. Replay
then matched the stock vectors and all three bypass drivers passed the
unmodified transcript before detecting all 52 faults.

The initial overlay refresh encountered a stale symlink. Each run now
creates a fresh game tree, checks four replacements and the unchanged
tiles tests, and checks K symbols in three test binaries. The first
graphics attempts found no suitable adapter. A cached Mesa ICD lacked
Wayland and XCB libraries. The existing Chromium SwiftShader ICD lets
all 18 formerly failing graphics cases run. Two render-lens seeds
accept any panic, limiting what those negative checks establish.

After the unmodified tests, the driver builds a second adapter with
switchable early returns at all 52 ABI calls used by the adapter and
example drivers. Its ordinary transcript matched stock. With each skip
enabled individually, 27 executions failed and 25 gave different output.
None passed unchanged. The two new change calls and both standalone
cell conversions are among these. The [audit response](AUDIT-RESPONSE.md)
maps the other findings to tests.

Registration refuses Bun 1.3.14 against the workspace floor of 1.4.5.
The full command runs the unfiltered tests and returns failure. See the
[stock](oracle/stock-failures.txt) and [adapter](oracle/adapter-failures.txt)
diagnostics. The host restriction on installs leaves this gate open.
