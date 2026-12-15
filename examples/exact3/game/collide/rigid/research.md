# Rigid source port study

## What ran

[observed] The [entry point](check.sh) joins the files in [modules](modules).
The game oracle is Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler moved during this lane. The [evidence](evidence.json)
records the rollout pin read for the run, the executable SHA-256,
the game rustc version and the host. The first 47 cases checked only
the low count word. A second checkpoint replayed 2,408 cases in 38
groups. The current suite extends both, with a separate single digest
group to keep Pilot work bounded.

[observed] [capture.py](oracle/capture.py) links each recording driver
against both libraries. All 107 integration cases emitted packets and
the 65,841 event records matched byte for byte. The index covers 39
height, 34 tile, 18 tile-face, 14 motion and two digest cases. It includes
2,433 packets, with 1,084 distinct window, motion and cold watch probes.
The trace also compares watch counts, refusal details, budget state,
revision history and change and listing order. Saved data is represented
by byte length and FNV, geometry by the test script's fingerprint.
This can miss a collision. The saved snapshots and part fingerprints
are native evidence. The three-arm replay does not replay all 65,841
events from serialized storage.

[observed] [private.rs](oracle/private.rs) includes the pinned arithmetic
and patch modules. A local read-only accessor exposes both mantissa
limbs, sign and exponent. A trait supplies the private fault query for
the rounding calls with NONE. [public.rs](oracle/public.rs) records real
receipt reads, successful and refused charges, failed sample updates,
repair, settlement, tile replacement, shape changes, errors and poses.
Together with seeded ranges and the fixed script this adds 2,802
vectors. The 3,886 packets pass in 62 groups plus one test of private
state and misuse on optimized native, ASan/UBSan with checks, Pilot
and wasm32. The digest is computed in K from the script inputs.
The native text including its newline matched the Cargo example.
Node read the same u64, 0x40daebf9e7dd8a75, from the wasm ABI.

[observed] The [staging script](oracle/adapter/stage.py) copies the test
tree and builds a replacement lib.rs from declarations, the four original
unit-test modules and [the adapter](oracle/adapter). Integration runs
all of the pinned crate's tests, including nine unit tests in development.
The one dependent is exact-game-physics-sources. Its runtime test exercises
accepted heights and part slots and its second test is a compile-fail
doctest. The evidence does not establish independent review, exhaustive
equivalence, performance parity or end-to-end wasm Cargo integration.

## Ownership and reuse

[observed] K owns the revision protocol in [revision.lsrk](revision.lsrk),
including the tentative charges, provenance proof, dirty-cell set,
span growth, refusal rollback and commit decision. It can run against
loaned buffers without Rust. K emits keys for reads from the game,
including boundary clipping, and decides writes, settlement, changes
and listing order. The adapter services these requests, retains Rust
Data types and traits for the original save path, and crosses the ABI
for callbacks. It allocates variable-sized buffers and stores the
resulting journal and receipt fields in the game. The PagedMap, Shared
and Layer dependency APIs remain in use for the Rust integration.
A K application must supply the same storage and callback services.
There is no general-purpose K persistence layer in this crate.

[observed] The vendored core and spatial declarations, tiles types,
library and queries are byte copies of the game ports. Collide source,
types, wide, near, pair and placed match the coherent set published in
game/tiles/vendor/game/collide. This keeps tiles and rigid on a single
copy of the records and functions. Base snapshot 004 supplies FNV and
radix formatting. No types file was edited. There is no local substitute
for another game's rigid logic. Signed checked dyadics, heap sorting
and the merge cursors are local K implementations of work done by Rust
integer operations, Vec sorting and iterators. There is no external
crate dependency.

[inferred] One cursor per input range trades allocation simplicity for
more work on sparse disjoint lists. Each emitted key scans all the
ranges. Rust merges active spans. This port can lose time on large
range sets. The ABI also incurs page lookups and separate calls for
samples, corners and callbacks. The count benchmark cannot estimate
those costs. The Rust code remains the shipping implementation.

## Friction and failed runs

[observed] Early rustc harness attempts hit E0463 until Cargo's build
output directories were on the dependency search path, E0624 on the
private Faults query and a missing CARGO_PKG_NAME for the test drivers.
Only the harness changed. In K a duplicate declaration led to a duplicate
Lean function number. Renaming the private entry to rg_dyadic fixed it.
Integer-only record imports could not express the nested floating-point
records in the shared sources. Joining preserves the vendor definitions.
K needed explicit u32 shift-count literals and a two-limb implementation
of i128 checked arithmetic.

[observed] The first wasm link failed with `undefined symbol: __multi3`.
The length products use wrapping multiplication after a bound from the
u32 length or an explicit division guard for retained bytes. The enlarged
test dispatcher later failed with `wasm32 Lean certify gate failed
(1737/2897 sites Lean-certified)`. Moving the error string loop alone
gave 1740/2898. Splitting the remaining operation groups passed. A test
loan held over a header write triggered LSR1003. A separate empty loan
fixed it. No compiler changes were made.

[observed] The first state driver assumed a write of negative zero
became the stored value. Reading back the accepted sample showed
canonical positive zero and fixed the next expected tally. The mutation
audit exposed missing second-axis 8,192 boundaries, private arithmetic
values lost to narrowing, missing empty-extent and stale receipt probes,
and insufficient checks of debug faults. A hand-seeded change to the
two excluded height stencil corners survived the first extended run,
`SURVIVED if field and ((dx== -2    if field and ((dx== -1`.
The order of the internal 14 keys now has explicit checks. A development
sweep started while the new helper was being wired in reported
`the command does not pass on the unchanged copy` on its last files.
Those runs seeded nothing. The final sweep requires a positive baseline
and the expected trial count for every file.
