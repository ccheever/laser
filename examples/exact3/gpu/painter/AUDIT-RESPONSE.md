# GPU painter audit response

## Round 3, review of 31a620780c on compiler 3214567e

The [current ledger](coverage.csv) and [evidence](evidence.json)
supersede the counts in earlier sections.

### H1. Public Gaussian weights

The original gpu_blur family still passed all 22 cases after Y1
changed the NaN radius to 1. [tiles.rs](oracle/tiles.rs) now feeds
NaN, positive infinity and negative infinity directly into the public
operation. The three radii are 0, 32 and 1. The NaN result starts with
1.0 and has 35 positive zeroes. Replay checks all 36 words. The family
passes 25 cases and both the vector stage and the family reject Y1 at
test_gp_geometry_12. [check.py](oracle/check.py) also seeds Y1 on its own
NaN row and requires a failed test in a completed three-arm report.
Y3 still fails, now at test_gp_geometry_21.

The [generated comparison](oracle/generated.rs) calls the unmodified
public Rust function on another 200,000 sigmas and checks the radius
and every weight bit. It includes arbitrary f32 words, nonfinite
values and inputs near the normal working range. This supplements
the 200,000 checks of each primitive against libm 0.2.16. We report
host library differences separately. The optimized host probe also
checks min and max on all four signed-zero pairs. The adapter passes
the target architecture into K for decoration edges. Boundary tests
exercise both target rules, half rounding, the shortest valid run,
nonfinite edges and a unit advance that rounds away.

### H2. Saved masks

The [sharing probe](oracle/clip_growth.rs) failed on the old adapter
after 2,000 saves. The original mask had only two owners where stock
Rust had 2,002. [clip.lsrk](clip.lsrk) now assigns a u64 slot and
writes one fixed-size tag and scissor record. Rust retains one Rc
lease at the corresponding slot for a mask. On restore K chooses the
slot to release. A save never serializes a mask. The nesting cost is
one fixed row and at most one reference per level, plus the distinct
masks themselves.

The probe replaces the current clip, restores, checks identity and
owner counts, tries an excess restore and compares a full applied mask
at both 2,000 and 8,000 saves. Peak RSS is measured in separate
processes. A separate local run also reached 300,000 saves on both
paths, past the estimated old word limit. The current equivalent of
Y4, changing the empty depth check to depth == 1, fails at
test_gp_geometry_7. [Boundary cases](oracle/boundaries/clip.lsrk)
exercise a slot past u32::MAX and the final two u64 depths without
allocating billions of rows. Adapter buffer growth for copies and
passes also caps the next allocation at the last representable word
count.

### H3. Cargo and graphics

I reproduced Cargo exit 101 with E0433 in doctests. The original
report missed that second failure behind device discovery. The
[wrapper](oracle/adapter/wrapper.py) now shares the five externs
with both forms of Cargo rustdoc flags. The check runs stock and
adapted suites, including doctests, and compares totals, failed names
and exits. A compiler failure, absent painter doctest result or
incomplete run fails the integration gate.

The Linux host has working Mesa lavapipe and SwiftShader software
Vulkan implementations. The enabled painter tests pass on both.
The reviewer observed 60 regular passes on Darwin on the earlier
revision. Linux builds 52 of those tests. One glyph_and_blur case
and seven memory_and_seeds cases are macOS-only. A new Metal run
is still needed to verify the changes on that platform.

### NOTE 1. Consuming the result

[perturb.py](oracle/perturb.py) changes a successful K result in a
test-only binding at one caller per process. It changes a scalar,
status or output data after the ABI call has succeeded. It checks
that the selected site was hit and that a caller panicked or the
output diverged from the stock trace. Crashes, timeouts and compiler
errors cannot earn a rejection. Eight sites initially survived.
The added API assertions in [bypass.rs](oracle/bypass.rs) now expose
all eight. Every one of 119 sites across 110 bindings is tested
individually.

[bypass.py](oracle/bypass.py) keeps the call inventory tests and
adds a control that still calls gp_ink but returns stock premultiplied
pixels. Its trace is identical and the caller ignores the perturbation.
The same change reaches the caller with the real adapter. The other
controls restore one caller or five whole modules.

### Other notes and mutation evidence

Rust still performs device calls and yields, retains typed batches,
assembles Frame commands, holds Arc bitmap loans and invokes the
rasterizer. The three affected rows remain partial. No serde derive
implements EXGL. The generated differential includes refusals, exact
error text and 1.2 million trials in each direction. All nine shared
base files match snapshot 007.

The three changed mutation families ran with a fast stored-vector
stage, 40 faults apiece and two jobs. The final samples refused 37
for gpu_blur, 38 for clip and 40 for positions. Five initial survivors
in positions led to the new edge tests. The five remaining equivalent
changes are in [mutation-survivors.tsv](mutation-survivors.tsv).
The check verifies hashes and keeps the 28 earlier records under
their own compiler pins. A copy with Y1 failed the hash check as well
as the two behavioral stages.

## Review of 03cc742837 on compiler 3214567e

The findings in this section use the numbering from the second review.
The [ledger](coverage.csv) credits ten complete source files at rung 2,
including raster.rs. Three source files still have host-owned work.

### G1. Snapshot index

The pre-edit check stopped at the index for snapshot 006. All nine
[vendored files](vendor/base) now match snapshot 007 byte for byte.
Only the index contents changed. The text module moved under 007, and
the builder, mutation runner and EXGL replay use that path.
[The snapshot check](oracle/snapshots.py) still requires the newest
shared snapshot. It passed in a Git archive with all snapshots present.

### G2. Overflow in public row endpoints

Commit d7635084b0 added 19 [Rust cases](oracle/geometry.rs) in mode 29
before changing K. The old implementation passed 12. Five trapped on
addition and two returned the wrong byte. The cases include starts
0xfffffff0 and 0xfffffff5 with width 0x20, queried at (5, 0) and
(0xfffffff5, 0). Both starts give zero at both queries in release.

[The K step](raster.lsrk) evaluates the endpoint even for different
rows. It wraps in unchecked builds and refuses overflow before changing
the cursor in checked builds. The [adapter](oracle/adapter/geometry.py)
raises the Rust panic on refusal. The [Cargo wrapper](oracle/adapter/wrapper.py)
forwards explicit overflow settings. In their absence the check follows
debug assertions. The [boundary suite](oracle/boundaries/raster.lsrk)
tests the last representable endpoint, the first overflowing endpoint,
an empty cursor and a count above 2^32 without allocating that many spans.

The [public API comparison](oracle/lookup.rs) checks 8,199 queries per
profile against stock Rust, including the two review inputs. It compares
the byte or panic for every query. Release and debug with checks disabled
had zero panics. Debug and optimized with checks enabled had 1,247 each.
All 32,796 outcomes matched. After each run a test-only binding flips the
low bit returned by gp_lookup_byte and requires the public result to
change from 7 to 6. This catches a caller that discards K's answer.

### G3. Unsorted masks

K now implements the pinned Rust partition_point probe order with a u64
base, remaining size and index. After each midpoint comparison the size
falls by floor(size / 2). A final comparison decides the insertion index.
The adapter only lends the requested span. The six-row mask now returns
7 at (5, 9) and (6, 9). All nine probes on that mask pass. A seeded
rounding change to the next probe fails on (5, 9). This deliberately
matches the pinned implementation on unsorted input. Rust does not
guarantee the same result for unpartitioned slices across versions.

### G4. Signed-zero tie

N5 survived all five old raster boundary tests. The new
test_gp_signed_zero_order checks both orders of the two zero encodings,
self-comparisons and adjacent nonzero values. Removing the tie-break
now fails this test. [The full check](oracle/extended.py) seeds N5
and the endpoint guard, wrapping operator, search size and equality
mutations. The raster boundaries also run on Wasm.

### Independent mutation replay

Each of the eight reviewer changes was reapplied separately in a
temporary copy with the [family runner](oracle/mutations.py). N2 now
changes the comparison that uses the computed endpoint.

| Change | Failing test |
|---|---|
| N1 | test_gp_geometry_0 |
| N2 | test_gp_geometry_3 |
| N3 | test_gp_refusal |
| N4 | test_gp_ink_193 |
| N5 | test_gp_signed_zero_order |
| N6 | test_gp_geometry_10 |
| N7 | test_gp_geometry_1 |
| N8 | test_gp_refusal |

The new sample initially missed the solid and masked counters,
horizontal edges and three failed arena pushes or calls. The raster
tests now check both counters, contour edge count, the fourth cut and
the propagation of failures through event sorting and row construction.
All 40 raster mutations fail. A tile with no copies also exercises an
exactly full slab. The [four new sweeps](oracle/mutation-counts.csv)
cover raster, inbox, cache and journal. The 27 unchanged files keep
their earlier pins and individual outcomes. Of 1,055 changes, 1,027
were refused, none timed out and [28 were equivalent](mutation-survivors.tsv).

### Remaining rows and test integrity

K now chooses the slot and writes the record on borrowed reply and tile
arrays. It decodes the resident glyph fields directly from the selected
bank. Rust retains device dispatch and typed batches, Frame construction,
shared bitmap lifetimes and the open rasterizer. The three rows stay
partial. The five untouched files still require a GPU or Metal.

Every laser test invocation in [check.py](oracle/check.py) reads the
version 2 JSON report. It requires the requested path, a complete entry,
all three arms, no fuel exhaustion, nonempty tests and consistent counts.
A seeded change must produce an actual failed test. Entry errors and
timeouts cannot count as mutation refusals.

### Clean export outcome

The [new evidence](evidence.json) records 1,540 fixed cases on all
three K arms and Wasm, 74 extra boundary tests with 19 also on Wasm,
and 157 rejected changes. All 119 adapter sites ran. Stock and adapted
Rust failed the same six tests at graphics device discovery. The check
wrote evidence and exited 1. The adapter passed 46 regular tests, seven
ignored tests run explicitly and all 51 dependent tests. The full
[comparison](research.md#verification-on-3214567e) includes the
updated Lean counts and compiler-independent frame hashes.

## Update 6 follow-up

The sections below this update describe the earlier audit runs. The
current [ownership ledger](coverage.csv) still has three partial rows.
The new [engine records](payload.lsrk) cover reply storage, glyph cache
inputs and results, and step and tile data. The adapter traces 117
direct sites. The unit tests require the fused cache operations. The
public API probe also requires direct lookup, placement and staging
bindings, which remain reachable through other public paths.

The [mutation counts](oracle/mutation-counts.csv) now include the
compiler that ran each file. Eight files were swept on 335a4d45 and
23 kept their raw 9d7587d8 results. Of 1,055 seeded changes, 1,026
failed, none timed out and [29 survived](mutation-survivors.tsv).
The new [generated submissions](oracle/record_cases.rs) found a real
NaN payload difference in fill opacity. The adapter passes the input
bits unchanged to K. The comparison covers status and exact output
bytes, including that payload. K also renders the shadow budget, copy
budget and per-operator tile refusals. The stock and adapted probes
compare all 20 messages. See [research.md](research.md) for
the current counts and the deliberate Rust replacements.

## Second audit at 3b5476346

The reviewer verified the claimed rung 2 with gaps at painter revision
66df0563a. The review found no wrong K answer on the tested inputs. The
five surviving changes showed missing tests. All twelve reviewer changes
now fail the corresponding family command. The new comparison uses
compiler 9d7587d8. [Coverage](coverage.csv) keeps the ten complete,
three partial and eight replayed rows at rung 2. Five rows remain at
rung 0. Only the coordinator can record independent confirmation.

### G1. Arc depth and zero width

[Geometry modes 27 and 28](oracle/geometry.rs) use a closed triangle
and a scaled rounded rectangle. The triangle widths are signed zeros,
the first two positive subnormals and one. They exercise both sides
of the half-width check, comparing contour words and remaining credit.
The radius-one rectangle at scale 3e7 needs 76,692 serialized words
for 38,345 points. A one-word output loan checks the exact required
size and unspent credit. A [private test](oracle/boundaries/path.lsrk)
also starts at depths 15 and 16 and checks point count and cost.

### G2. Blur refusals

[Direct tests](oracle/boundaries/blur.lsrk) cover the following pairs.
The negative controls in [extended.py](oracle/extended.py) must fail
a running test. A compilation failure is insufficient.

| Guard | Accepted | Refused |
|---|---|---|
| Box divisor | left 4294967293 and right 1 | left 4294967294 and right 1 |
| Shadow image area | 65535 × 65537 | 65536 × 65536 |
| Blur extent with six pixels of padding | width 4294967289 | width 4294967290 |

The image test also feeds sparse spans at opposite corners through
gp_shadow, reaching the refusal before allocation. The independent
sweep found another box boundary. Its test extracts the unchanged
function prefix before the first loop to check admission of a line
with n + right equal to u32::MAX. The full routine rejects one more.
These are private storage and index limits. The public blur charge
still accepts u64::MAX and distinguishes overflow.

### G3. Hardware-dependent integration

The new stock and adapted runs on Linux both fail six tests before
rendering. The loader finds no suitable graphics adapter. No test is
disabled or reclassified as passing. The full command writes evidence
and exits 1. The frame comparison checks bytes before execution.
The Metal examples and platform-specific memory, pixel and device tests
still require a Mac with Metal and the shader bake.

### G4. Wasm geometry

[check.py](oracle/check.py) runs the same 408 geometry vectors on Wasm
and all three native arms. Each mode gets a separate replay entry to
avoid a Lean cutpoint failure. The runner refreshes the view of Wasm
memory after growth. See [research.md](research.md) for the equivalent
overflow test that avoids LLVM's missing wide multiplication helper.

### G5. Adapter call sites

[The trace](oracle/bypass.py) records the Rust caller file, line and
column after each successful K call. It checks all 106 direct sites for
96 bindings against both the [committed inventory](oracle/required-sites.txt)
and the generated adapter. A cache hit and a populated raster cache in
[the probe](oracle/bypass.rs) cover two previously unobserved glyph
sites. Restoring five Rust modules removes 12 required bindings.
The test also requires the gpu_blur.rs call of gp_ink to disappear
while the glyph.rs call survives. A separate control restores only
premul_color from stock Rust. It requires identical answers, all 49
original probe bindings and exactly one missing call site. The stock
probe still checks values.

### G6. Unused device snapshots

Removed all seven unused device files. The sole retained dependency
is schema.lsrk, byte-identical to the sibling device schema at this
merge. All nine vendored base files match snapshot 006, as checked by
[snapshots.py](oracle/snapshots.py). There was no stale base entry.

### Reviewer mutation replay

Run `python3 oracle/mutations.py NAME` in a temporary crate copy.
Each unchanged family passed. Each single edit below was then tested
against the same committed Rust answers and private cases.

| Edit | NAME | First failure |
|---|---|---|
| a1, depth limit 15 | path | test_gp_geometry_2 |
| a2, strict right edge | raster | test_gp_geometry_3 |
| a3, strict adjacent span | raster | test_gp_adjacent_spans |
| a4, three corners | path | test_gp_geometry_46 |
| a5, charge one cap point | stroke | test_gp_geometry_31 |
| a6, v3 run size 16 | glyph | test_gp_exgl_60 |
| a7, checked subtraction | producer | test_gp_pair_0 |
| a8, strict divisor guard | blur | test_gp_blur_overflow |
| a9, omit area refusal | blur | test_gp_blur_overflow |
| a10, omit padding refusal | blur | test_gp_blur_overflow |
| a11, allow zero half-width | stroke | test_gp_geometry_2 |
| a12, reject zero sigma | blur | test_gp_geometry_0 |

K now returns EXGL error text, advances driver phases, computes atlas
origins and publishes upload cursors. The [driver tests](oracle/boundaries/driver.lsrk)
cover retries and rollback. The three source rows remain partial for
the allocation and dispatch work described below.

## Earlier audit at aa1a78cb3

### F1. Maximum blur charge

Commit 4712bb2f4 added the five failing examples in
[the audit cases](oracle/boundaries/audit.lsrk) before the implementation
changes. All five failed on the old K in native, sanitizer and Pilot.
`gp_blur_samples` now returns availability separately from the u64 output.
For the 5e9 rectangle at (-10,-10) and sigma zero, 4294967289 by
4294967291 returns Some(u64::MAX). Increasing the width by one returns
None. Geometry mode 19 uses Rust's actual Option result. The public Rust
probe also compares both outcomes through the adapter.

### F2. Rotation, radius and Gaussian math

Removed the private approximations. The committed shared code supplies
`base_sincosf`, `base_hypotf` and `base_exp`. The two angle regressions
use bits 0x3b1b2970 and 0xd355a117. The finite radius returns 0x3fb50aea,
and the artificial quarter arc with [infinity, NaN] charges 11236.
[The math reference](oracle/math/Cargo.toml) locks libm 0.2.16.
[The generated tests](oracle/generated.rs) compare 200,000 inputs per
function for sine, cosine, hypot and exp, preserving signed zero and
comparing NaNs by class. The platform comparison in evidence.json
records differences and maximum ULP distance separately. The rotation
vectors use sincosf and the private Rust weight oracle substitutes
libm::exp at its sole exponential call.

### F3. Descending edges

The strip rasterizer collects edges, performs stable bottom-up merge
sorts and compacts duplicate cut values after sorting. Each sort takes
O(n log n) comparisons and O(n) scratch. This removes insertion shifts.
The scan still checks pairs of overlapping edges for crossings.
`growth` in oracle/generated.rs checks all mask words at 2,000, 8,000 and
20,000 descending edges and records both times. Rust rasterize includes
flattening. K receives the already flattened contour. The timing is a
growth observation on a shared host, with no speed threshold.

### F4. Refusals, mutations and rerunnable file comparisons

The full check discovers every [boundary file](oracle/boundaries),
requires a nonempty three-arm result per file and runs the following
negative controls. A compile error alone cannot satisfy these controls.

| Audit case | Observable result and control |
|---|---|
| M1 | Mode 19 accepts sigma 2^20 and refuses 2^20 + 1. The strict comparison fails. |
| M2 | Mode 19 distinguishes the full u64 charge from overflow. Removing the guard fails. |
| M3 | Mode 7 pins the half-sigma coverage floor. Changing the inclusive comparison fails. |
| M4 | The old exponential cutoff is gone. Mode 22 compares the complete array at sigma 0.09 and rejects a zeroed tail. |
| M5 | Mode 20 uses a 45-degree corner and width 2. Limit bits 0x3f8a8bd3 and the preceding float distinguish miter and bevel. A strict comparison fails. |
| M6 | The EXGL fixtures include a range ending at the text length. Refusing equality fails. |
| M7 | Mode 21 clips a rectangle whose first side is a collinear quadratic. Treating it as linear changes the state tag. |
| M8 | The private subdivision test starts the same nonflat curve at depths 17 and 18. Stopping at 17 changes the point count and remaining credit. |
| M9 | The copy replay tests 4095 + 1 and 4096 + 1. A 4095 limit rejects the valid job. |
| M10 | The handle test covers MAX-1 plus 1 and plus 2. Removing the overflow check fails. The Rust suite also runs the expected overflow panic. |

The four requested per-file differentials can be replayed independently
from committed Rust answers using `python3 oracle/mutations.py NAME`.
The full command regenerates the answers from the pinned Rust tree.

| NAME | Rust producer and compared values |
|---|---|
| clip | oracle/geometry.rs modes 4, 5, 11, 12 and 21 compare scissor and mask application, state words, save and restore. |
| destination | oracle/main.rs compares all 26 operator predicates. Also run NAME copies for 30 cases from oracle/copies.rs covering regions, groups, budgets and refusals. |
| resources | oracle/engine.py joins the stock observer for pipeline selection and 64 blur offsets. Also run NAME bindings for oracle/resources.rs with eight creates, 37 pipeline descriptors and 24 release sequences. |
| stroke | oracle/geometry.rs modes 2, 20 and 27 compare 62 expansions, including both open and closed paths, style choices, exhaustion and remaining credit. |

The separate kmutate sweep used the command in [README](README.md) on
every top-level implementation file. It tested each unchanged copy
first, then up to 40 faults per file with the default seed. The command
joins the copied source, retains code reachable from the selected tests,
compiles with Lean and forced checks and replays committed vectors and
boundary cases. Record-only types.lsrk had no eligible sites. Shared
immutable dependencies and test code are outside this sample.
[Per-file counts](oracle/mutation-counts.csv) and [individual
outcomes](oracle/kmutate.tsv) record 891 seeded changes, 865 refusals,
zero timeouts and [26 equivalent survivors](mutation-survivors.tsv).
This sample is separate from the negative controls in check.sh.

### F5. Public operations and adapter bypass

[Geometry adapters](oracle/adapter/geometry.py) now call K for
Transform::map_point, Transform::clip_to_device, box_pass, RowSpan::at
and SparseStripMask::coverage. Modes 23–26 cover the mapping, clipping,
strided box pass and span boundaries. The host lends one Rust span at
a time during the binary search. K updates the search bounds and reads
the selected coverage byte. A missing span returns zero.

[The bypass check](oracle/bypass.py) runs the same assertions on stock
Rust and the adapted API. Test bindings record calls only after a K
function returns successfully. It also runs the crate's internal tests,
including ignored ones, with traced bindings. The required lists persist
if an adapter call is removed. Every binding mentioned in the adapted
source must have been observed. Returning default answers fails the
value assertions or the required-call check. Restoring blur, clip, stroke,
gpu_blur and raster from stock Rust in a disposable copy preserves the
answers but loses 12 required calls. The check requires that exact loss.

Rust still assembles typed batches, holds dynamic objects, forwards
replies and yields during polling in gpu.rs. It retains bitmap loans,
cache objects and rasterizer dispatch in glyph.rs. It marshals tile and
glyph queues and owns Step and Frame storage in encode.rs. These three
rows remain partial. No serde derives provide codec behavior.

### F6. Generated EXGL comparison

[The seeded generator](oracle/generated.rs) compares 1,200,000 v3
encodes and 1,200,000 v1–v3 decode attempts with Rust. It varies text,
nested line, run and glyph counts, float bits and flags. Faults include
truncation, invalid UTF-8, count overflow, magic and version changes,
nonfinite values, trailing bytes and bit flips. It compares document
words or exact public errors and reports the first mismatching case.
The 318 fixed vectors still run in three native arms and Wasm.

## Reproduction and limits

[check.sh](check.sh) takes its tools and trees from the environment.
Cargo artifacts come from its JSON output. The check records the
compiler pin, executed rustc version, Rust revision and host. It checks
vendored base files byte for byte against snapshot 006 and rebuilds
all five libraries. The standalone K build uses no Rust tree.

See [evidence.json](evidence.json) and [research.md](research.md) for
measurements. The six remaining GPU failures occur at adapter discovery
in both stock and adapted Rust. The wire comparison stops before GPU
execution. Metal examples, device-specific memory tests and GPU pixels
remain unverified on this host.
