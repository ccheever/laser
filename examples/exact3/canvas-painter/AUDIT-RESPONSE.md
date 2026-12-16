# Canvas painter audit response

## Independent verification of a1328beb9e on compiler 3214567e

The reviewer marked the port **VERIFIED** with no open findings. The
clean macOS arm64 check passed in 32 min 47 s. The reviewer matched
46 edge cases and one million generated contexts with 2,500,846
translation calls, including float signs and path sharing. These results
apply to the reviewed revision. The changes below affect verification
only. All nine source rows remain complete and all seven test rows
remain replayed at native rung 3.

- **M10, stop interpolation.** I reproduced the miss with the old
  464-case native driver. The existing float and parameter comparisons
  caught this mutation in the review. [Two Rust recordings](oracle/scenes.rs)
  now exercise decimal and exactly representable stops. On the mutant,
  extra60 fails and extra61 passes. The normal driver passes both.
  [stop_precision](oracle/mutations.tsv) also requires a failed test in
  the three-arm check. The [gradient sweep](oracle/gradient-sweep.tsv)
  rejected all 40 edits in the fast stage and had no timeouts.
- **M9, addition order.** The two rounded products are unchanged when
  interchanged. The sum including the sign of zero is identical, and
  NaNs compare by class. [The ledger](mutation-survivors.tsv) records
  the equivalence. The other eight mutations and the three old seeds
  were rejected by the reviewer.
- **Skipped or discarded results.** [The observer](oracle/audit.py)
  enumerates adapter functions, trait methods, publication and collection.
  A second call changes a K result after the binding reports success.
  The probe must detect the change. All 13 normal controls passed,
  all 13 skips failed and all 13 substitutions of correct answers failed
  specifically because the changed K result was ignored. Both shader
  implementations now have controls. The live cursor still returns to
  300 after each of 128 calls.
- **Evidence and dependencies.** The math probe reports its measured
  libm difference counts. Base verification now follows the latest
  published contents even if the directory label changes. All seven
  copies match 007. An identical scratch snapshot labeled 008 passed,
  and a one-byte change failed. A separate scratch test rejected changes
  to the sweep pin, K, tests, vector, script, vendor and result ledger.

The earlier responses below refer to their own revisions.

## Ownership follow-up on compiler 3214567e

The latest instruction calls for completing each remaining source row
after demonstrating K ownership and agreement with Rust. This supersedes
the earlier request to leave gradient.rs partial for the freeze. The
earlier reviews below describe the code and evidence at those revisions.
An independent freeze check remains external to the lane.

The previous Rust adapter compared the current snapshot address with a
stored address, held a second copy of the gradient kind and used two
hash maps to deduplicate snapshots and paths while reversing a draw list.
The standalone K definition now emits the normalized key on insertion,
and its paint result specifies a new stop range or reuse of the current
handle. K also supplies the gradient kind. For the public API cp_publish
orders the commands and assigns path and stop handles, including aliases
that are separated by other commands. The Rust adapter constructs the
required Arc and PaintList values. K clears the temporary forwarding
words before the next collection.

The [revision probe](oracle/revisions.rs) compares the unmodified Rust
gradient definition with K on one million paint attempts. Checks include
900,000 samples, 100,000 refusals, 400,000 additions, 100,000 removal
attempts and 300,000 reuses. The [bypass tests](oracle/skip.rs) require
completed K calls even where a Rust answer would agree, including the
head of a one-command list and a transparent empty gradient. The new
private checks compare the returned handles and confirm the next
collection drops every dead block.

Seed 7 initially rejected 38 of 40 gradient edits and 16 of 16 store
edits. The [remaining two edits](oracle/update7-faults.tsv) now fail.
For a concentric radius shrinking from one to zero and a point at
distance two, the later root 3 implies a negative radius. Only the
earlier root −1 is valid. The other test samples a line at parameter
zero with a first stop at 0.75. Skipping the first-stop case made
the mutant access a nonexistent preceding stop. Both tests still
pass in the unmodified suite. The twelve unchanged files retain
their third review results under 335a4d45.

The first post-change check stopped at the boundary probe because its
instrumentation still looked for a read-only publication call. Commit
0554bc7c5e updates that call site in the probe. The final clean run of
that commit, including both expanded edge tests, completed all 128
commands with the expected status. All 184 files in the archive kept
their original hashes. The [evidence](evidence.json) records 465 passing
three-arm cases, 47 rejected K mutations, 12 rejected adapter bypasses,
51 painter and 32 dependent tests on both implementations, and 44 Wasm
vectors. The 76,747-callback trace and 1,293 boundary attempts retained
the original reference hashes.

## Third review on 2026-12-15

The coordinator keeps gradient.rs partial at rung 2 pending the freeze
review. Translation is at native rung 3. Commit c2e28d51ff lowered both
rows while the signed-zero and compaction findings were open. The
previous responses below describe earlier implementations and runs.

### 1. Missing gradient colors and negative zero

Commit 52ac848b4d recorded Rust answers before the implementation change.
The uncorrected K replay passed four of seven new cases. Three failed
on optimized native, ASan/UBSan and Pilot. Sessions extra50 through
extra52 exercise the empty linear gradient on a 4 by 2 canvas, a
zero-length line with a stop, and a radial gradient with no valid
root. All have GlobalAlpha(-0.0). The populated line in extra53
distinguishes a valid color that still needs multiplication by alpha.

Rust returns four positive zeros before multiplying when there is no
parameter or no stop. Commit f462569c69 makes cp_sample_gradient write
those four words explicitly. The caller can reuse a nonzero destination.
The empty_color and no_parameter mutations exercise each condition.

### Comparing float results directly

[float.rs](oracle/float.rs) and [float_inputs.rs](oracle/float_inputs.rs)
compare two consecutive callbacks on each of one million new contexts.
Both implementations receive the same decoded image. The test compares
Debug and Display for errors and the order, variants, operators, rules,
every path coordinate, clip transform, blur sigma and ink of each
successful list. For each shaded draw it compares four channels at every
pixel of the 7 by 9 canvas, plus four distant points including u32::MAX
and neighboring integers at the binary32 precision boundary. The test
reports the input bytes and the first differing result. NaNs compare
by class. All other values compare by bits, including signed zeros.

The generator enumerates all opcodes with operands. It sweeps each of
151 positions, including representative variable payloads, through
both zeros, both infinities, NaN, and the smallest subnormal and largest
finite number of each sign. A mask per position checks the sweep.
Additional scenes mix random f32 and f64 bit patterns, large lines,
degenerate gradients, shadows, images, paths, transforms and clipping.

[parameters.rs](oracle/parameters.rs) compares a separate million
gradient inputs before output stages can hide differences. It uses the
Rust gradient module from the libm reference. The raw tests exercise
each coordinate, matrix entry, stop position and channel, global alpha
and both angle arguments at the same extremes in the appropriate
precision. They compare offset presence and value, angle, dither and
premultiplied color. The final sample comparison uses valid stop and
color ranges because the Rust clamp requires a valid alpha bound.
The public test compares the refusals for invalid operands.

This method exposed two more errors. Float case 24 returned alpha
0x80000000 in Rust and 0x00000000 in K for a destination-out solid.
The same loss was reproducible for the copy operator's eight-bit
gradient layer. Commit 4cf8d48415 recorded both and the positive-zero
control before correction. Only the control passed. Commit c12bcd31e1
preserves the sign when rounding a normalized zero, without changing
the integer byte representation. All ten recordings then passed on
three arms. The solid_sign and layer_sign faults exercise these paths.

### 2. Clear rectangle overflow and the image crop boundary

The reviewer withdrew Finding 2 because the full callback trace already
caught mutation G. Session extra55 now exercises y + height overflow
with finite y + width in the native driver too. Session extra56 places
a pixel center exactly at the left source boundary, covering mutation D.
The clear_height and strict_crop faults replay the auditor's edits.

### 3. Huge-line translation

Session extra54 uses the auditor's exact 7 by 9 canvas, linear endpoints
and two stops. The huge_translation fault changes the evaluation order of
the binary64 translation when the squared length overflowed binary32.
The original expression follows Rust. The new recordings and generator
exercise the difference that passed the previous full check.

### 4. Collection after publication and rollback

The [bypass probe](oracle/skip.rs) compares batches of 32 rectangles
against stock Rust. It alternates success with a malformed second list,
then checks the K allocation cursor and command head after each callback.
The cursor returns to 300 words, the command chain is empty and the
loan stays at 2,048 words after warmup. These are separate measurements
of live storage and retained capacity.

In a disposable copy [audit.py](oracle/audit.py) counts completed calls
at the generated Rust binding, after the foreign status check. The
observer saw 128 collections for 128 callbacks. Skipping cp_collect
must fail. The size bypass returns the correct dimensions directly
from the header, so that rejecting it requires observing the K call.
The integrated Cargo suites use the ordinary uninstrumented binding.

### Verification and independent mutations

The [evidence](evidence.json) comes from an archive of 7720b66113
with compiler 335a4d45 and base snapshot 006. All 181 files in the
archived crate retained identical hashes. The 118 recorded commands
had the expected exits, including 43 failing K mutations and ten
rejected adapter bypasses. The positive tests passed 463 cases on
three arms, 51 painter and 32 dependent tests each on stock and on K,
and 34 solid and ten engine vectors on Wasm. This was Linux x86_64.
The lane had no macOS arm64 host.

I ran kmutate with seed 6 and a 600-second timeout, selecting 16 edits
per implementation file and 40 for gradient.lsrk. Nine unchanged files
started with the previous 452-case driver. The other five used 462
cases, including a fresh run on solid.lsrk after correcting the rounding.
The preliminary solid run is excluded. The first pass rejected 233 of
248 edits with no timeouts. I replayed the 15 survivors against the
corrected implementation and expanded tests. The [third review ledger](oracle/third-audit-faults.tsv)
identifies the seven edits now rejected and the eight equivalent edits
explained in [mutation-survivors.tsv](mutation-survivors.tsv).

The extra assertions in [edges.lsrk](oracle/edges.lsrk) check removal
of shadowed definitions while retaining a neighboring ID, error code
90 versus an unknown code, raw color before dithering, a stop allocation
one word short, the top crop edge, dash offset across ShadowColor and
each rectangle operand overflowing binary32 before addition. These
extend existing tests. After the archive run I reran the affected
68-test suite on all three arms against the identical engine, verified
that its evidence entry matched, and reran the 462-case native driver.

## Second audit on 2026-12-15

Commit 0d7a29d1f lowered the rows under investigation and refreshed
the base snapshot. The first audit response is retained below as history.
[Current evidence](evidence.json) uses the compiler supplied by K_PIN.

### 1. Narrowed drawImage rectangles and exhausted point credit

The Rust operation tests dimensions for exact zero before clipping and
conversion to f32. A nonzero dimension may become zero after either
operation. Rust Path::rect still emits four points and Close. K had
reused the strokeRect rule for a collapsed segment, emitting two points.

I recorded the Rust answers in 2ed142963 before the fix. The original
three-arm replay passed only two of seven new cases. Sessions extra43,
44, 45, 47 and 49 failed. They cover the smallest positive f64 width,
a height of 1e-46, clipping against source width or height 1e60, and
two negative tiny dimensions. The 1e-30 and exact-zero controls passed.
In a separate [public callback comparison](oracle/draw.rs) a single list
with 1,100,000 draws of the first rectangle returned Ok with 1,100,001
commands in K. Rust returned Exhausted("a flattened image").

Commit 557e338aa restricts the shortcut to strokeRect. The drawImage
caller now sends all four points to the shared flattener, so the path
and point credit follow the Rust result. No additional charge is guessed
by the binding. The large callback now gives the same refusal and Display
text. test_cp_tiny_draw checks exactly four points and one short after
the image has been named. The fixed draw_collapse and draw_credit
mutations restore the erroneous shortcut.

### 2. Current shared base snapshot

The stale-file list had no entry for this crate, but the audit identified
the 002 text copy. All seven files under vendor/base are now from 006.
Each build checks every file against the newest published snapshot,
prints the match and records it in the evidence. Replacing text.lsrk
with the 002 version in a scratch copy caused the build to refuse it.
The standalone build with Rust tree and lane variables unset passed.

### 3. Differential with actual shaded paths

[shaded.rs](oracle/shaded.rs) adds an independent deterministic run to
the existing generated recordings. It supplies a decoded image before
drawing, sets up gradients with stops and applies pattern transforms.
The check compares Debug and Display on errors, command counts, path
and shader signatures and verb counts. One in 32 inputs gets an
additional 8 by 8 pixel comparison when shaded. NaNs compare by class
and signed zeros by bits. The first mismatch includes the recording.

| Kind | Inputs | Refused | Shaded draws | Additional pixels |
|---|---:|---:|---:|---:|
| drawImage | 220,000 | 28,084 | 144,697 | 286,848 |
| Pattern | 220,000 | 17,327 | 202,673 | 403,776 |
| Linear | 220,000 | 0 | 220,000 | 440,000 |
| Radial | 220,000 | 36,922 | 183,078 | 363,008 |
| Conic | 220,000 | 0 | 220,000 | 440,000 |

All 1,100,000 results matched, including 82,333 refusals. The remaining
successful commands include empty draws. The table counts 970,448
shaded draws and 1,933,632 additional pixel comparisons.

### 4. Image boundaries

test_cp_image_lengths checks U+07FF and U+0800, including insufficient
credit for the three-byte scalar. test_cp_exact_tap distinguishes a
coordinate exactly at the upper edge under clamp, transparency and
repeat, with samples on both sides. The fixed utf8_length and exact_tap
mutations exercise the two changes accepted by the audit driver.

### 5. Signed zero in radial roots

The suspected difference was reproducible. At the origin, radii
1e-200 and 1e150 at the same centre yield roots -0 and +0. Rust selected
+0 and K returned 0x8000000000000000. That failure preceded the K change.
When two valid roots compare equal numerically, cp_radial now prefers
positive zero over negative zero. [roots.rs](oracle/roots.rs) compares
the raw private Rust offset with K in both orders and with two negative
zeros. The expected signs are positive, positive and negative.
test_cp_radial_sign and the root_total and root_tie changes check the
order independently of the resulting colour.

### 6. Freestanding WebAssembly

Update 4 fixed internal arenas. The first full link still failed on two
__multi3 references in blur area calculations. The K helper now handles
area overflow by checking 32-bit halves and the carry. The Wasm linker
exports all 33 canvas-painter functions in the generated header and
leaves unused GPU dependency entry points private. Both module builds
and Node checks are mandatory. [engine.js](oracle/engine.js) checks the
four corners, Close and point charge on five drawImage inputs at exact
and insufficient credit. The final engine imports no host functions.

### Verification on compiler 9d7587d8

A clean archive at 4b4d1aa15 ran the entire check on Linux x86-64
with Rust 1.100.1. All 177 files under the crate had the same SHA-256
digests afterwards. The run used the published base snapshot alongside
the crate and no lane variables. [Evidence](evidence.json) records
105 commands with 36 expected K failures and nine rejected bypasses.
The native rung is 3 for nine source files and seven unchanged Rust
test and fixture files. The Wasm checks exercise a subset of the ABI.

| Check | Verified result |
|---|---|
| Optimized native, ASan/UBSan and Pilot | 317 sessions with 394 callbacks, 34 solid cases, 68 private and edge tests, 33 boundary groups and one binary32 regression |
| Rust stock and through K | Each passed 51 crate and 32 dependent tests with zero ignored |
| Callback comparison | 76,747 calls including 4,940 refusals, plus 6,923 image submissions |
| Limits | 1,293 calls with 1,070 successes and four constructors compared separately |
| WebAssembly in Node | 34 solid and 10 full engine cases |
| Rust libm 0.2.16 | All 1,400,000 results matched, comparing NaNs by class |

The three-arm private and edge suite also passed after test additions
in 6b6558325, 09de71660 and 8b7073e51. The joined implementation and
the command, exit status and counts were identical to the archive run.
No macOS arm64 system was available.

### Final check on compiler 91ed8193

The entire check ran again from a clean archive of 12cbe182a with the new
compiler and Lean checker. It includes all test additions above. All 178
files retained the same hashes. The K-only build also passed with the Rust
tree and lane variables unset. The two checks agreed on all results in
the table, both vector digests, generated comparisons, 36 fixed mutations,
nine bypasses and Lean counts. Ten rustc commands differ in the order of
the same dependency arguments. The evidence records the actual invocations.

### Independent mutations for the second audit

I used kmutate with seed 1 and 40 edits per file on all 14 local
implementation files. Each copy joined its own K and used the committed
vectors. The tests grew during the campaign. The first ten files used
9d7587d8. A compiler rollout interrupted the records run and the following
unchanged baseline failed its Lean check. I discarded that records run
and used the matched 91ed8193 tools for records, translate, collect and
errors. The unchanged baseline then passed 452 cases.

Of 560 faults, 546 were refused immediately, 13 survived and one timed
out. Replaying the timeout in dashes failed test_cp_held_shadow.
New checks rejected six survivors. They exercise empty and populated
gradients, zero-area pixel writes with a negative width, the first failed
restore after a pixel write, rectangle and circle arenas with space for
only a Move, and allocation of an empty clear path. Moving the clear
edge arena to its caller shifted four sampled statements by one line.
I reapplied those four edits as well and all four failed tests.

[The complete list of initial exceptions](oracle/second-audit-faults.tsv)
identifies the tests and the [seven equivalences](mutation-survivors.tsv).
The new horizontal edge case is equivalent because the scan skips both
orders before computing a slope. In total 553 edits were rejected. This
sample does not establish exhaustive branch coverage.

## First audit and initial response

The audit found four wrong pixels in the native translation path. Commit
`aad7921d7` lowered the affected coverage rows during investigation.
Commit `b91024162` added the Rust recordings and committed their answers
before changing the implementation. In a five-case three-arm replay the
old K failed `test_cp_extra38` through `test_cp_extra41`. Only the conic
centre control passed. The recordings are in [scenes.rs](oracle/scenes.rs)
and [scenes.bin](oracle/scenes.bin). The check compares the scene stream
from the Rust reference and from the K-backed Rust interface with that
fixture, then replays the inputs directly in K.

### 1. Repeating patterns at infinity

A scale of 1e-308 or -1e-308 sends the sample at (2, 0) to infinity.
The remainder is NaN. In [image.lsrk](image.lsrk), `cp_tex_index`
now implements the finite result of Rust's min by choosing the final
texel for an unordered remainder. Cases 39 and 40 cover both signs for
Repeat. Case 41 covers RepeatX. All three require blue from the second
texel of the two-pixel image. The fixed `repeat_inf` fault removes that
branch.

### 2. Linear gradient with an overflowing squared length

[gradient.lsrk](gradient.lsrk) uses `base_hypot` on the widened
differences in the overflow branch. The audited transform places the
first sample at a double stop at 0.5000000596046448. The old square root
of a sum of squares yielded 0.5 and selected red. Case 38 requires
the blue sample. The `large_linear` fault reinstates the old expression.
`test_cp_coincident` also checks identical endpoints, tiny nonzero
distances whose squares underflow, and zero radii.

### 3. Shared math and independent references

The private turn implementation was removed. The four K files in
[vendor/base/007/libm](vendor/base/007/libm) match the shared port
byte for byte. The implementation calls the shared sincosf, hypot,
square roots, fused multiply-add and Euclidean remainder.
[The math probe](oracle/math/main.rs) links Rust libm 0.2.16 and the
same K library as the adapter. It checks the seven outputs on 200,000
inputs each. NaNs compare by class and all other results by bits.
There were no differences against libm. On this Linux x86-64 host,
std differed on 20,673 hypot, 1,335 sine and 1,304 cosine inputs.
The maximum difference was one ULP. The other four outputs matched std.

[The check](oracle/audit.py) also selects libm for the corresponding
operations in a disposable copy of the Rust painter when computing
reference answers. Stock tests run separately on the original tree.
The host math measurements do not supply the expected vectors.

### 4. Conic NaN guard and boundary mutations

At the exact centre (0.5, 0.5) the slope is 0/0. The K guard must
return positive zero. `test_cp_zero_angle` checks both the angle and
the mapped offset by bits. Case 42 checks the painted first stop.
The fixed `angle_nan` fault is the reviewer's M7 change to the guard.
The negative tests require a failing K assertion after compilation.

The two former clear-scan survivors could visit billions of empty rows.
They have been removed from the equivalence list. The raster loop now
gets both bounds from `cp_row`. `test_cp_scan_limits` checks the clamps,
including interior rows on a canvas of height u32::MAX.

### 5. Provenance, test counts and integration

[check.py](oracle/check.py) takes K_PIN and EXACT3_PIN from the environment,
validates the full commit hashes and records the compiler binary hash and
rustc version. It no longer consults a shared pin file. Cargo library paths
come from artifact messages. [integrate.py](oracle/integrate.py) compares
the test counts from the two runs by package and target, including ignored
tests. The check also measures the number of arms and validates the K
test totals against the functions in each generated source.

The adapter passes opcode numbers and raw source bytes into `cp_label`.
K looks up opcode names, quotes image sources and computes error text.
A Rust generator recreates [the committed table](tables/debug.lsrk) with
the pinned toolchain. K quoting matched Rust Debug on all 1,112,064 Unicode
scalars. The adapter lends storage, interns static reasons, materializes
GPU values and dispatches external traits. It has no serde decoder.

A separate scratch adapter skips one entry at a time. All nine controls
matched the reference and all nine early returns failed comparison.
[generated.rs](oracle/generated.rs) compared one million recordings via
canvas_list and one million prefixed calls through Context::translate.
Each had 494,732 refusals. It also compared one million image names with
repeat submissions and checked one million raw sources against Rust UTF-8
validation, including 911,042 invalid inputs. Failures include the input.

### 6. Binary32 literals

Compiler update 3 fixed defect 03. On 2f0700f0 the generated engine C
uses float literals such as `2.55000000000000000e2f` at the division
site. [The original failing expression](oracle/f32.lsrk) is now a required
three-arm regression. The circle, raster ramp, events and narrow stroke
checks remain in place.

### Clean checkout and coverage

The first revision and harness ran from an archive of 215afb8ec on
Linux x86-64 with Rust 1.100.1 and compiler 2f0700f0. All 168 files under
the archived crate directory had identical hashes after the run.
`./check.sh build` also passed with fresh cache and output directories
and RUST_TREE, R, KPORT and LANE_ROOT unset. The ordinary check used
RUST_TREE, with KPORT and LANE_ROOT unset. macOS arm64 remains untested.

That run recorded all 16 coverage rows at native rung 3.
The nine complete sources have 2,277 newlines and the seven replayed test
files have 2,016. Each of the original and integrated suites passed 51
crate tests and 32 dependent tests, with none ignored. The trace comparison
matched 76,747 callbacks, 4,940 refusals and 6,923 image inputs. The limit
probe matched four constructors and 1,293 calls, including 1,070 successes.

Three-arm replay passed 310 sessions with 387 callbacks, 34 solid cases,
11 private tests, 52 edge checks and 33 boundary groups. The binary32
regression also passed. All 30 fixed mutations failed their intended
tests, including M7 and both pixel regressions. The separate native driver
also rejected M7 and both unconditional clear-scan clamps.

The solid Wasm module passed 34 vectors under Node. On that pin the full engine
failed the freestanding build with `unknown type name 'LaserArena'`.
[The isolated arena example](oracle/arena.lsrk) failed on the same pin.
The check preserves the failed build's status and diagnostic.

### Additional clear regression

The independent run exposed another shape fault after the clean run.
Setting the first row unconditionally to each edge's top can miss rows
when the closing edge starts below the minimum. For a 4 by 2 rectangle
at the origin, transform [1, -0.5, 0, 1, 0, 2] and a 4 by 4 canvas,
Rust's original shapes::aliased returned spans [3,4), [1,4), [0,3),
[0,1) with 80 of 100 points remaining. I extended `test_cp_clear_fit`
with these answers, then reran the affected private suite using the
check's generator and the same engine. All 63 passed on three arms with
the same command and counts recorded in the evidence. The native driver
passed all 440 cases and rejected the changed comparison on reseeding.
No implementation or binding changed after the clean run.

### Independent mutation results

The audit campaign used kmutate seed 1, 40 changes for each of the 14
local K implementation files, with the native driver in each copy.
Tests were added during the campaign. Of 560 changes, 545 were refused
immediately, 15 survived and none timed out. I reapplied all 15 edits
to the final 440-case driver. Nine more were refused. The resulting
554 refusals include the one-past-end pixel read caught by a checked
access. The other six preserve the result. The [audit ledger](oracle/audit-faults.tsv)
maps the 15 edits to their tests or [equivalence explanations](mutation-survivors.tsv).
The equality edit on shapes.lsrk line 137 listed for the earlier campaign
differs from the unconditional assignment rejected in this one.
