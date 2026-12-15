# Canvas painter audit response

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
[vendor/base/006/libm](vendor/base/006/libm) match the shared port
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
