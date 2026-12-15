# SVG parser audit response

## Round 3

The narrow review in `AUDIT-2.md` confirmed the path and transform
implementations at rung 3. Neither finding required a K change.
The [coverage rows](coverage.csv) and shared math sources are unchanged.

### G1 · Four gaps in replay

All four edits passed the original 363 Wasm replay tests. Native
comparison already caught the skew edit. The other three passed the
reviewer's whole check. [The generator](oracle/vectors.rs) now takes
all four expected results from Rust with libm 0.2.16. Each isolated
[edit](oracle/mutations.txt) fails its corresponding K replay test.

| Vector | Input | Difference caught |
|---|---|---|
| 351 | `M 0 0 A 1e18 1e18 0 0 0 1 0` | At zero angle and zero sweep, changing `>` to `>=` draws four cubics in place of one. |
| 352 | `M0 0 +10 +20` | Dropping the plus sign from implicit repetition loses the line and whole-path success. |
| 353 | `[68.75, 398.875, -467.875, 387.875, 289.5, -290.625]` applied to `(1.2, 0.1)` | Regrouping the y sum changes `0x4362d000` to `0x4362d002`. |
| 354 | `skew(0)` | Reversing the two zero branches changes `skewX(0deg)` to `skewY(0deg)`. |

### G2 · Signed-zero ties

[README](README.md#reference-and-comparisons) identifies both target
files and explains Rust's target-specific results for equal zeros.
[The evidence writer](oracle/evidence.py) matches the complete file
bytes in the joined runtime used for native and Wasm. It requires a
single match and records the path in `signed_zero_profile`. Both joins
were checked locally. Only the arm64 build ran against Rust here.

### Check results

A clean archive of 6a24ed8ad passed `./check.sh` with compiler
2f0700f0. [Evidence](evidence.json) records 370 three-arm passes,
367 Wasm passes, 78 rejected mutations, 5 stock and 5 adapted SVG
passes and 153 dependent passes. The native comparison also passed
one million cases per grammar and one million adapted arcs. The
[negative adapter test](research.md#round-3-verification) failed as
expected when the adapter returned defaults without calling K.

## Round 2

The previous arc mismatch is resolved against the required Rust
reference. [Coverage](coverage.csv) lists seven complete implementation
files and one replayed test file, 1,535 lines in total. The highest
claim is rung 3. Independent confirmation belongs to the coordinator.

### F1, N1 and N4 · Math and wrong answers

I added all four reported paths and both signs of rotation 0x7ec5af4f
to [the Rust vectors](oracle/vectors.rs) first. Against libm 0.2.16
the original K failed all six on native, sanitizer and Pilot. The
pre-fix replay passed 174/184, also exposing four signed-zero cases
on arm64. The old implementation differed on 13,064 of the reviewer's
million arcs, including 4,904 changes to the command ends.

[The join](join.sh) now includes the unchanged base/libm kernels and
dependencies from 95645d51d. The private double-double implementation
and its records are gone. Rotation, skew and elliptical arcs use
base_m_sincos, base_m_tan and base_m_arc. The scaled-arc guard uses
base_hypot. The angle ratio is clamped before acos. Inversion binds
the f32 numerator to a typed local before division (silent defect 03).

[reference.py](oracle/reference.py) asserts the exact eight substitutions
in a scratch copy of the pinned Rust. The [locked package](oracle/Cargo.lock)
uses libm 0.2.16. All four audit paths match over the ABI and in replay.
[adapter_check.rs](oracle/adapter_check.rs) found zero differences in
1,000,000 paths, 99,644 rotations and 99,644 skews. [math.rs](oracle/math.rs)
checks 100,000 direct K calls per function before narrowing, 500,000
in total. All matched libm.

The previous K differed from glibc on 792 of the million arcs (289
counts and 503 coordinate-only cases). The reviewer's libm-to-glibc
comparison was 4,615 and 7,657 respectively. The new K differed from
macOS platform Rust on 6,956 counts and 11,281 coordinate-only cases.
[The study](research.md) separates those comparisons and records the
measured ULP distances. Linux figures are from the audits. I ran this
revision on macOS arm64.

### F2–F4 and N6 · Geometry and signed zeros

A stored NaN yields to a number on either axis. The caller-built
Move(NaN, 0), Line(1, 1) now gives (1, 0, 0, 1). The shared color
extrema and viewport calculations use the [documented target tie
rule](README.md#reference-and-comparisons). Opposite signed zeros select
the right operand on x86-64 and the numerical min (−0) or max (+0)
on arm64. The host oracle checks both orders bitwise. NaNs compare by
class. The adapter matched all 14,641 two-point bounds and 1,936
viewport mappings. The private scale test exercises both profiles.

### F5 and N2 · Missed mutations

All five round 2 seeds now fail [the replay](oracle/replay.lsrk).
These are the zero-based test numbers reported by the mutation run.

| Edit | Case | Failing vector |
|---|---|---:|
| Ignore uppercase E | `M0 0 l1 1E2` | 41 |
| Drop U+000B | `scale(2)` followed by vertical tab | 45 |
| Keep the control point across close | `M1 1 Q 2 2 3 3 Z T 4 4` | 42 |
| Reassociate affine addition | (1.2, 0.1) with the audit matrix | 47 |
| Reflect across families | Q followed by S, and C followed by T | 43 and 44 |

The U+0085 and NaN-scale cases now run in K too. The previous
exponent, seventh coordinate, singular threshold and U+00A0 seeds
remain, as do curve depth, URL quotes and the four-piece threshold.
[The mutation list](oracle/mutations.txt) contains 74 isolated edits.
Only a failing test after compilation counts. Node's `Error: FAIL`
and laser test's `FAIL` have separate diagnostic prefixes.

I ran kmutate with its default 40-fault sample on each of the 14
handwritten runtime, record and generator files. The rotation wrapper
had one candidate and types had none. Of 481 seeds the initial command
refused 424 and accepted 57. This was a discovery sweep during
development. It includes a no-progress loop stopped after 63 seconds
and does not claim 424 test assertions. Subsequent runtime sweeps
bound Node execution separately. The committed vectors and private
tests address 45 survivors. [The other 12](mutation-survivors.tsv)
have equivalent results. I re-seeded the affected conditions including
each ambiguous operator occurrence. The missing-open guard now has a
private u32 maximum-offset test and a retained mutation. The development
sweep is separate from the 74 runtime failures in the gate.

### F6, N3 and N5 · Reproduction and evidence

The generated IDs, shared dependencies and compressed vectors are
committed. A standalone join needs no Rust checkout. Cargo JSON
selects schema and dependency paths. The checker takes K_PIN and
EXACT3_PIN from the environment, obtains rustc --version from the Rust
tree, and checks executable checksums around the run. It runs native
checks first and records unavailable Wasm linking when necessary.
The four direct arc comparisons and the million adapted cases must
pass. A difference from the platform library is recorded separately.
An assertion failure exits nonzero. [Evidence](evidence.json) records
the three-arm, Lean, Wasm, native, mutation and integration counts.

### F7 and F8 · Cost, dependencies and adapter

[The rectangle run](research.md#current-rectangle-baseline) includes
allocation, conversion and drop. The timing order changed across pairs.
The adapter requests 1,616 bytes in five allocations per call against
400 in three. Large input and u32 slice limits remain.

The current color, num and base/libm copies were compared byte for byte
with their sources. The three original constants come from checked K
exports. Runtime pack_rgba calls K. Rust cannot evaluate that FFI call
in a const context. The adapter provides no const replacement. Original
Rust tests and the dependent exact-kernel-style tests run through K in
the integration copy. Schema generation covers the pinned JSON subset.
