# Exact3 scalar math

The reference is rust-lang/libm 0.2.16 with default features, pinned by
Exact3 Cargo.lock. The contract uses exact words for every non-NaN
result, including signed zeros, infinities and subnormals. A NaN must
correspond to a NaN. The same rule applies to every host, the Rust
oracle, the integrated public calls, all four K execution paths and
the exhaustive binary32 square-root comparisons. Platform measurement
also reports raw differences so that callers can see the cost of
preserving payloads.

K produces the positive quiet word 0x7ff8000000000000 or 0x7fc00000 for
invalid arithmetic. Some operations handle operands directly in integer
space. For example, sqrt quiets an input NaN and retains its payload,
exp passes an input NaN through, and fabs clears the sign. NaN selection
in arithmetic follows the arm64 port. FMA checks signaling NaNs first,
starting with the addend. An invalid product takes precedence over a
quiet addend. Rust's output word can differ by CPU and code generation.
For sqrtf(0x80000001), x86-64 libm returns 0xffc00000 and K returns
0x7fc00000. Callers serializing NaNs should decide explicitly which
word they require. The game workspace enables force-soft-floats in
tests and under Miri. The reference for these rows uses default features.

The tree-wide search for Rust calls to sinh, cosh, scalbn and ldexp
(including the f32 spellings) found none. The names in js/admit are
strings, and those in game/clips are comments. Exponent scaling remains
private to this module. See [coverage](coverage.csv) and the
[audit response](AUDIT-RESPONSE.md).

## Interface

Pass IEEE words by value, u64 for binary64 and u32 for binary32.
Use the same width for the result. This keeps payloads and negative zero
intact even when K float casts canonicalize NaNs. The caller owns the
arguments and publishes the returned word. K owns the arithmetic and
temporary stack values for one synchronous call. No shared state, host
callbacks, allocation or cleanup protocol. Domain errors return IEEE
values. Discard the result on an unexpected trap.

Each column names the Rust function and its K entry. The argument order
is Rust's, including y then x for atan2. For sin_cos select the cosine
with a final bool. powi takes a signed i32 exponent. The last group has
no libm equivalent and uses Rust std as reference.

| Rust method or operation | binary64 | binary32 | Arguments |
|---|---|---|---|
| hypot | libm::hypot → base_hypot | libm::hypotf → base_hypotf | x, y |
| sqrt | libm::sqrt → base_sqrt | libm::sqrtf → base_sqrtf | x |
| cbrt | libm::cbrt → base_cbrt | libm::cbrtf → base_cbrtf | x |
| mul_add | libm::fma → base_fma | libm::fmaf → base_fmaf | x, y, z |
| abs | libm::fabs → base_fabs | libm::fabsf → base_fabsf | x |
| copysign | libm::copysign → base_copysign | libm::copysignf → base_copysignf | x, y |
| trunc | libm::trunc → base_trunc | libm::truncf → base_truncf | x |
| floor | libm::floor → base_floor | libm::floorf → base_floorf | x |
| ceil | libm::ceil → base_ceil | libm::ceilf → base_ceilf | x |
| round | libm::round → base_round | libm::roundf → base_roundf | x |
| round_ties_even | libm::roundeven → base_roundeven | libm::roundevenf → base_roundevenf | x |
| % | libm::fmod → base_fmod | libm::fmodf → base_fmodf | x, y |
| exp | libm::exp → base_exp | libm::expf → base_expf | x |
| exp_m1 | libm::expm1 → base_expm1 | libm::expm1f → base_expm1f | x |
| exp2 | libm::exp2 → base_exp2 | libm::exp2f → base_exp2f | x |
| ln | libm::log → base_log | libm::logf → base_logf | x |
| ln_1p | libm::log1p → base_log1p | libm::log1pf → base_log1pf | x |
| log2 | libm::log2 → base_log2 | libm::log2f → base_log2f | x |
| log10 | libm::log10 → base_log10 | libm::log10f → base_log10f | x |
| powf | libm::pow → base_pow | libm::powf → base_powf | x, y |
| sin | libm::sin → base_sin | libm::sinf → base_sinf | x |
| cos | libm::cos → base_cos | libm::cosf → base_cosf | x |
| sin_cos | libm::sincos → base_sincos | libm::sincosf → base_sincosf | x, cosine |
| tan | libm::tan → base_tan | libm::tanf → base_tanf | x |
| asin | libm::asin → base_asin | libm::asinf → base_asinf | x |
| acos | libm::acos → base_acos | libm::acosf → base_acosf | x |
| atan | libm::atan → base_atan | libm::atanf → base_atanf | x |
| atan2 | libm::atan2 → base_atan2 | libm::atan2f → base_atan2f | y, x |
| min | libm::fmin → base_fmin | libm::fminf → base_fminf | x, y |
| max | libm::fmax → base_fmax | libm::fmaxf → base_fmaxf | x, y |
| rem_euclid | std::f64::rem_euclid → base_rem_euclid | std::f32::rem_euclid → base_rem_euclidf | x, y |
| fract | std::f64::fract → base_fract | std::f32::fract → base_fractf | x |
| signum | std::f64::signum → base_signum | std::f32::signum → base_signumf | x |
| powi | std::f64::powi → base_powi | std::f32::powi → base_powif | x, n |
| to_degrees | std::f64::to_degrees → base_to_degrees | std::f32::to_degrees → base_to_degreesf | x |
| to_radians | std::f64::to_radians → base_to_radians | std::f32::to_radians → base_to_radiansf | x |
| next_up | std::f64::next_up → base_next_up | std::f32::next_up → base_next_upf | x |
| next_down | std::f64::next_down → base_next_down | std::f32::next_down → base_next_downf | x |

## Using the library

Join the top-level `*.lsrk` files in lexical order in one K module.
The table and the constants are part of the K sources. No Rust tree is
needed at build or call time. The only host math primitive used for
square roots is Laser's scalar sqrt instruction. Use nearest-even
rounding, gradual underflow, `-ffp-contract=off -fno-fast-math` and
the standard Laser runtime. A K caller can evaluate a 3-4-5 triangle with
`base_hypot(x: 0x4008000000000000,y: 0x4010000000000000)`. Its result
is `0x4014000000000000`. Pass raw words whenever NaN details matter.

The 60 libm rows use the corresponding libm semantics even when an
Exact3 caller uses a platform method. Pay particular attention to
`hypot` and to the choice between equal signed zeros in `fmin` and
`fmax`. The 16 std-only rows use Rust's inherent methods directly as
oracles. Their names in coverage.csv use Rust spelling. A suffix `f`
on the K entry always selects binary32. The line counts there are the
sizes of the defining libm modules, with zero for std methods. Shared
modules occur more than once. Do not sum the column as ported lines.
The sources are adapted from libm 0.2.16 under [its licenses](libm-LICENSE.txt).

## Reproduce

Run from this directory with the coordinator environment sourced.
Set RUST_TREE to the Exact3 checkout or let it default to EXACT3_BASE.
LASER, LASER_LEAN_CHECK, K_PIN (or LASER_PIN), EXACT3_PIN and
RUSTUP_TOOLCHAIN identify the tools and reference. [The recorded run](evidence.json)
used `91ed8193ec878057442a32463ff2c33e4a7b57be`
and `rustc 1.100.1 (20ddd0171 2026-11-25)`. Set
CARGO_TARGET_DIR and LASER_CACHE_DIR for persistent caches. Otherwise
the runner uses temporary storage. Python 3.9+, Clang with sanitizers,
ar, Node and Rust with Cargo are needed. The only registry prerequisite
is cached libm 0.2.16. All Cargo builds run offline and locked. The
scratch manifests omit the dev dependency no-panic, used only with the
disabled assert_no_panic configuration. The test sources are unchanged.

```sh
./check.sh
./check.sh bench
./check.sh full
```

The first command rebuilds both targets, checks Lean, harvests test
calls, replays Rust vectors, checks mutations, runs the adapter suites
and regenerates evidence.json. The Rust reference comes from a locked
registry dependency. The harness instruments public entry arguments in
a separate scratch copy, leaving the tests intact. Yet another copy
replaces each scoped public Rust body with a call to a generated K
binding. The private Rust implementation outside those bodies stays in
the upstream suite. The dependent crates are exact-color and
exact-game-math. The latter also runs its normally ignored exhaustive
binary32 square-root test in release mode. Its comparison allows any
pair of NaNs. The default check independently compares all 2^32 inputs
to libm::sqrtf on optimized native K under the same NaN-class rule.
It compares the adapter's unit and doctest counts with the local
harvest, including platform-specific cases. It also runs both
dependents with their original Rust math to check the local counts.

The integration stage then checks that each public result comes from
K. It links the adapter against a temporary K library that returns
distinct finite values for each entry and each component of sincos.
The routing tests must observe these values on all public inputs.
Restoring the original Rust bodies in a separate build must produce
a named result mismatch in every routing test. These controls are
separate from the comparisons against unmodified Rust answers.

Cargo metadata and Laser verification return JSON. Their stderr goes
to `diagnostics.log` in the scratch directory printed by the runner,
so lock messages cannot corrupt the JSON or the volume logs.

The benchmark reports nine rotating Rust/K/Rust samples on 262,144
hypot calls. The full command runs both preceding commands, 65,536 random
cases per function on Pilot and 200 million on the other targets. It regenerates
[volume.json](volume.json) and takes substantially longer. For individual
ranges or functions use the following forms.

```sh
./check.sh volume 200000000 hypot hypotf
./check.sh pilot 8192 0 hypot hypotf
./check.sh pilot 199934464 65536
```

The last command continues the full set from index 65,536. It is a
multi-day run. Only the first 65,536 random cases per function were
measured on Pilot in addition to the default suite. Each shard uses
128 inputs per test to stay within Pilot's default fuel budget. The two native
builds and Wasm check the same longer stream against Rust. The driver
sends three input words and the result to Wasm in bounded batches.
Each run starts SplitMix64 at 0x12480016. Three quarters of samples
use uniform words. One quarter concentrate magnitudes near 1. A failed
comparison stops the run. All non-NaNs require exact agreement.

## Mutation checks

The default command replays seven previously missed audit edits
in [audit.tsv](oracle/audit.tsv), as well as one mutation per public
entry. In particular, the 49/50-bit range reduction cutoff is tested
on adjacent words. Raising that threshold must fail the sin, cos, tan
and sincos tests independently.

Guards whose branches can round to the same word have separate
tests. A test-only copy of the function tags which branch it reached
on a real input, using the original arithmetic and predicate. Earlier
returns bypass the tags. Separate tests inspect the initial cube-root
estimate and the low bits of two polynomial coefficients. The public implementation stays unchanged.

For an independent scan, use the commands below. The fast check joins
the K in the current copy, verifies it with Lean, calls all 76 entries
through the native ABI and runs the private tests. Its frozen fixture
contains little-endian u64 records (entry index from coverage.csv,
three input words and a Rust answer), compressed with gzip.
Run `./check.sh freeze` to refresh this file from unmodified Rust
answers after changing the vector generator. The normal check also
regenerates reference answers independently in scratch.

```sh
for file in *.lsrk; do
    kmutate "$file" --root "$PWD" --run 'python3 oracle/mutate.py'
done
python3 oracle/recheck.py
```

Each kmutate invocation reports its own survivors. The second command
reapplies the originally accepted edits that now have tests, plus
six changes to intermediate values and decisions and all eight edits
from the [second review](oracle/round2.tsv). These include the
coefficient and seed changes that can disappear under final rounding.
Equivalent cases are in [mutation-survivors.tsv](mutation-survivors.tsv).
The second review table, [guards.tsv](oracle/guards.tsv),
[recheck.tsv](oracle/recheck.tsv) and [intermediates.tsv](oracle/intermediates.tsv)
refer to K source lines.
Update them alongside edits that move those lines.

## Platform comparison

```sh
CARGO_TARGET_DIR="$SCRATCH/target" ./check.sh platform 200000000 > "$SCRATCH/platform.txt"
```

Only Python, Rust, the system math library and cached libm 0.2.16
are needed in this mode. Each row gives the name, number of inputs,
differing words, differences excluding pairs of NaNs, NaN versus
number differences, maximum ULP distance among non-NaNs and first
example. The example contains three generator words, then the Rust
and platform results in hex. Ignore unused input words. The low bit
of the second word selects the cosine in sincos. The runner calls C
symbols directly, using rint for roundeven under nearest-even rounding
and Rust's platform sin_cos for the paired result. There is no libm
counterpart for the std-only rows.

The platform and the crate can disagree on overflow itself. The Linux
reviewer found that for powf(0x3f7ffff7, 0xcd0c9090) the platform
gives 0x788669a8, about 2.18 × 10^34. The libm shortcut for very large
exponents gives positive infinity. For powf(0x3f7ffff5, 0x4d0fed32)
the platform gives 0x0000004c and libm gives zero. K follows libm in
both cases. Both pairs are in the default replay.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and boundary generation | 649 |
| Python runner, replay, mutations and volume validation | 725 |
| Python adapter and test overlay | 261 |
| JavaScript Wasm drivers | 37 |
| Private K tests | 68 |
| Shell entry | 23 |

The counts exclude data, manifests and generated code. None of these
lines count as K implementation.

## Measurements

The two experiments below use different corpora. Counts are comparable
within a column. **ULP** means the distance in representable steps for
pairs of non-NaN words. A sign change at zero fails word comparison even
though its distance is zero. **Class** counts a NaN paired with a number
or infinity. **Both NaN** counts only pairs with different encodings.

### macOS arm64, platform symbols against libm

Each row used the same 200,000,000-case generator as the long check.
The independent Linux reviewer also ran this command against glibc
2.39. On Linux 36 of 60 entries differed, 34 after excluding NaN pairs.
On macOS those counts were 47 and 39. See [volume.json](volume.json)
for individual first examples.

| Entry | Differing words | Both NaN | Class | Numeric | Max ULP |
|---|---:|---:|---:|---:|---:|
| hypot | 6,891,806 | 73,262 | 0 | 6,818,544 | 1 |
| hypotf | 8,752,280 | 585,278 | 0 | 8,167,002 | 1 |
| sqrt | 0 | 0 | 0 | 0 | 0 |
| sqrtf | 0 | 0 | 0 | 0 | 0 |
| cbrt | 16,140,422 | 36,592 | 0 | 16,103,830 | 1 |
| cbrtf | 0 | 0 | 0 | 0 | 0 |
| fma | 0 | 0 | 0 | 0 | 0 |
| fmaf | 0 | 0 | 0 | 0 | 0 |
| fabs | 0 | 0 | 0 | 0 | 0 |
| fabsf | 0 | 0 | 0 | 0 | 0 |
| copysign | 0 | 0 | 0 | 0 | 0 |
| copysignf | 0 | 0 | 0 | 0 | 0 |
| trunc | 36,592 | 36,592 | 0 | 0 | 0 |
| truncf | 293,389 | 293,389 | 0 | 0 | 0 |
| floor | 36,592 | 36,592 | 0 | 0 | 0 |
| floorf | 293,389 | 293,389 | 0 | 0 | 0 |
| ceil | 36,592 | 36,592 | 0 | 0 | 0 |
| ceilf | 293,389 | 293,389 | 0 | 0 | 0 |
| round | 0 | 0 | 0 | 0 | 0 |
| roundf | 0 | 0 | 0 | 0 | 0 |
| roundeven | 36,592 | 36,592 | 0 | 0 | 0 |
| roundevenf | 293,389 | 293,389 | 0 | 0 | 0 |
| fmod | 0 | 0 | 0 | 0 | 0 |
| fmodf | 0 | 0 | 0 | 0 | 0 |
| exp | 4,269,675 | 36,592 | 0 | 4,233,083 | 1 |
| expf | 4,320,107 | 293,389 | 0 | 4,026,718 | 1 |
| expm1 | 3,214,977 | 36,592 | 0 | 3,178,385 | 1 |
| expm1f | 3,384,801 | 293,389 | 0 | 3,091,412 | 1 |
| exp2 | 94,833 | 0 | 0 | 94,833 | 1 |
| exp2f | 641,563 | 293,389 | 0 | 348,174 | 1 |
| log | 1,289,903 | 18,279 | 0 | 1,271,624 | 1 |
| logf | 1,815,241 | 146,725 | 0 | 1,668,516 | 1 |
| log1p | 1,597,258 | 18,279 | 0 | 1,578,979 | 1 |
| log1pf | 2,151,798 | 146,725 | 0 | 2,005,073 | 1 |
| log2 | 143,342 | 18,279 | 0 | 125,063 | 1 |
| log2f | 1,617,535 | 146,725 | 0 | 1,470,810 | 1 |
| log10 | 145,213 | 18,279 | 0 | 126,934 | 1 |
| log10f | 1,703,798 | 146,725 | 0 | 1,557,073 | 1 |
| pow | 2,101,387 | 22 | 0 | 2,101,365 | 1 |
| powf | 1,972,441 | 1,682 | 0 | 1,970,759 | 1 |
| sin | 4,781,935 | 0 | 0 | 4,781,935 | 1 |
| sinf | 13,777,980 | 0 | 0 | 13,777,980 | 1 |
| cos | 4,775,647 | 36,471 | 0 | 4,739,176 | 1 |
| cosf | 11,007,091 | 293,405 | 0 | 10,713,686 | 1 |
| sincos | 4,742,625 | 0 | 0 | 4,742,625 | 1 |
| sincosf | 22,697 | 0 | 0 | 22,697 | 1 |
| tan | 50,032,801 | 0 | 0 | 50,032,801 | 3 |
| tanf | 23,929,729 | 0 | 0 | 23,929,729 | 1 |
| asin | 52,884,685 | 51,554,992 | 0 | 1,329,693 | 1 |
| asinf | 925,904 | 0 | 0 | 925,904 | 1 |
| acos | 6,464,085 | 73,338 | 0 | 6,390,747 | 1 |
| acosf | 60,452,502 | 0 | 0 | 60,452,502 | 1 |
| atan | 1,665,791 | 36,592 | 0 | 1,629,199 | 1 |
| atanf | 3,733,238 | 293,389 | 0 | 3,439,849 | 1 |
| atan2 | 10,583,232 | 0 | 0 | 10,583,232 | 1 |
| atan2f | 40,362,978 | 0 | 0 | 40,362,978 | 2 |
| fmin | 73,255 | 23 | 73,232 | 0 | 0 |
| fminf | 585,216 | 1,648 | 583,568 | 0 | 0 |
| fmax | 73,268 | 36 | 73,232 | 0 | 0 |
| fmaxf | 585,801 | 2,233 | 583,568 | 0 | 0 |

### Linux x86-64, Rust std against libm

The independent audit on glibc 2.39 and Rust 1.100.1 supplied this
table. It measured Rust std methods on the reviewer's boundary,
random and exhaustive inputs. This explains the larger sample sizes
and the separate sine and cosine rows. The C symbol and the Rust
method may follow different implementations. The two fmax rows include
opposite signed zeros. The large powf distance measures the shortcut
described above. Values in the last column are hexadecimal words.

| Entry | Inputs | Differing words | Both NaN | Class | Numeric | Max ULP | Worst input → libm, std |
|---|---:|---:|---:|---:|---:|---:|---|
| hypot | 2,403,154,420 | 113,184,594 | 4,898,884 | 697 | 108,285,013 | 1 | `c055d58a0902de01,c040800000000002` → `4057573d6d689386`, `4057573d6d689387` |
| hypotf | 2,401,667,709 | 97,922,003 | 7,052,275 | 1,083 | 90,868,645 | 1 | `6ce3ee,7fffff` → `a80d07`, `a80d08` |
| sqrt | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| sqrtf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| cbrt | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| cbrtf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| fma | 2,405,832,000 | 0 | 0 | 0 | 0 | 0 |  |
| fmaf | 2,404,574,296 | 0 | 0 | 0 | 0 | 0 |  |
| fabs | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| fabsf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| copysign | 2,403,154,420 | 0 | 0 | 0 | 0 | 0 |  |
| copysignf | 2,401,667,709 | 0 | 0 | 0 | 0 | 0 |  |
| trunc | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| truncf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| floor | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| floorf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| ceil | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| ceilf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| round | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| roundf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| roundeven | 2,416,417,680 | 0 | 0 | 0 | 0 | 0 |  |
| roundevenf | 4,698,648,894 | 0 | 0 | 0 | 0 | 0 |  |
| fmod | 2,403,154,420 | 0 | 0 | 0 | 0 | 0 |  |
| fmodf | 2,401,667,709 | 0 | 0 | 0 | 0 | 0 |  |
| exp | 2,416,417,680 | 47,408,224 | 1,731,296 | 0 | 45,676,928 | 1 | `bff849247ffffffd` → `3fcc0e20199b83f6`, `3fcc0e20199b83f5` |
| expf | 4,698,648,894 | 36,362,979 | 8,843,885 | 0 | 27,519,094 | 1 | `b8a670c7` → `3f7ffacc`, `3f7ffacd` |
| expm1 | 2,416,417,680 | 2,088,294 | 1,732,162 | 0 | 356,132 | 1 | `bfec2d1cd9fa64f3` → `bfe2bbd207130835`, `bfe2bbd207130836` |
| expm1f | 4,698,648,894 | 8,844,982 | 8,843,356 | 0 | 1,626 | 1 | `40710000` → `4228c345`, `4228c344` |
| exp2 | 2,416,417,680 | 1,352,405 | 0 | 0 | 1,352,405 | 1 | `c043687a9f1aee15` → `3d822c6521958707`, `3d822c6521958708` |
| exp2f | 4,698,648,894 | 9,102,232 | 8,842,155 | 0 | 260,077 | 1 | `42b17942` → `6bd55043`, `6bd55044` |
| log | 2,416,417,680 | 17,325,232 | 866,796 | 0 | 16,458,436 | 1 | `235459ffffffff` → `c0861c1d236e668a`, `c0861c1d236e6689` |
| logf | 4,698,648,894 | 22,205,653 | 4,422,369 | 0 | 17,783,284 | 1 | `48104d96` → `413e7446`, `413e7447` |
| log1p | 2,416,417,680 | 1,784,985 | 865,712 | 0 | 919,273 | 2 | `bfd2bec400000001` → `bfd62e4420e1ff12`, `bfd62e4420e1ff10` |
| log1pf | 4,698,648,894 | 4,931,489 | 4,422,448 | 0 | 509,041 | 1 | `479dd1ad` → `4134cbec`, `4134cbed` |
| log2 | 2,416,417,680 | 2,528,610 | 866,100 | 0 | 1,662,510 | 1 | `411496960ffabc39` → `40325d1e91df64f0`, `40325d1e91df64f1` |
| log2f | 4,698,648,894 | 19,212,497 | 4,421,905 | 0 | 14,790,592 | 1 | `3f851f53` → `3d67def4`, `3d67def3` |
| log10 | 2,416,417,680 | 1,244,078,636 | 1,207,130,449 | 0 | 36,948,187 | 2 | `3fe2b8000044b833` → `bfcdcec96f10746c`, `bfcdcec96f10746a` |
| log10f | 4,698,648,894 | 2,377,421,433 | 2,344,833,884 | 0 | 32,587,549 | 2 | `3f88ffff` → `3cf1c01b`, `3cf1c01d` |
| pow | 2,403,154,420 | 43,573,644 | 7,600 | 509 | 43,565,535 | 1 | `fffffffffffff,bfd0000000000001` → `4fe6a09e667f3cc8`, `4fe6a09e667f3cc7` |
| powf | 2,401,667,709 | 39,150,282 | 22,034 | 897 | 39,127,351 | 117020248 | `3f7ffff7,cd0c9090` → `7f800000`, `788669a8` |
| sin | 2,416,417,680 | 50,274,270 | 0 | 0 | 50,274,270 | 4 | `42dfc6d309f89140` → `bd0023835bd45536`, `bd0023835bd45532` |
| sinf | 4,698,648,894 | 31,887,740 | 0 | 0 | 31,887,740 | 1 | `c7ad37f9` → `bf34e4aa`, `bf34e4a9` |
| cos | 2,416,417,680 | 54,040,636 | 0 | 0 | 54,040,636 | 8 | `7506ac5b262ca1ff` → `bc214ae72e6ba22f`, `bc214ae72e6ba227` |
| cosf | 4,698,648,894 | 30,809,380 | 0 | 0 | 30,809,380 | 1 | `485363e1` → `3d93b6f2`, `3d93b6f3` |
| sincos_s | 2,416,417,680 | 50,283,273 | 0 | 0 | 50,283,273 | 4 | `430fc6d309f89140` → `3d3023835bd45536`, `3d3023835bd45532` |
| sincos_sf | 4,698,648,894 | 31,888,604 | 0 | 0 | 31,888,604 | 1 | `488b5b26` → `3d7ae511`, `3d7ae512` |
| sincos_c | 2,416,417,680 | 54,041,799 | 0 | 0 | 54,041,799 | 8 | `7506ac5b262ca1ff` → `bc214ae72e6ba22f`, `bc214ae72e6ba227` |
| sincos_cf | 4,698,648,894 | 30,805,673 | 0 | 0 | 30,805,673 | 1 | `c802f746` → `3f34cf61`, `3f34cf60` |
| tan | 2,416,417,680 | 47,469,535 | 0 | 0 | 47,469,535 | 14 | `f506ac5b262ca1ff` → `43bd9ba9a7975636`, `43bd9ba9a7975644` |
| tanf | 4,698,648,894 | 348,674,504 | 0 | 0 | 348,674,504 | 1 | `3ff30003` → `c03c4b92`, `c03c4b93` |
| asin | 2,416,417,680 | 1,431,680,377 | 1,427,789,965 | 0 | 3,890,412 | 1 | `bfba3e8efffffffb` → `bfba4a620c094afa`, `bfba4a620c094af9` |
| asinf | 4,698,648,894 | 2,399,567,093 | 2,390,262,323 | 0 | 9,304,770 | 1 | `babffffa` → `babffffe`, `babfffff` |
| acos | 2,416,417,680 | 1,435,894,723 | 1,427,755,629 | 0 | 8,139,094 | 1 | `bfd62e42fefa2c5e` → `3ffecb9ef8b62778`, `3ffecb9ef8b62777` |
| acosf | 4,698,648,894 | 4,177,572,276 | 2,390,267,880 | 0 | 1,787,304,396 | 1 | `433b18` → `3fc90fda`, `3fc90fdb` |
| atan | 2,416,417,680 | 21,087,144 | 1,733,406 | 0 | 19,353,738 | 1 | `c05f7ffffffff0ef` → `bff9017978de541c`, `bff9017978de541b` |
| atanf | 4,698,648,894 | 1,825,788,612 | 8,842,849 | 0 | 1,816,945,763 | 1 | `be638e27` → `be5feab0`, `be5feaaf` |
| atan2 | 2,403,154,420 | 257,310,454 | 5,036 | 0 | 257,305,418 | 2 | `401aa629a81b2c72,405aa00000000000` → `3faffcbc7b4a0287`, `3faffcbc7b4a0285` |
| atan2f | 2,401,667,709 | 291,392,735 | 15,340 | 0 | 291,377,395 | 1 | `5f7ffffd,80000001` → `3fc90fdb`, `3fc90fda` |
| fmin | 2,403,154,420 | 0 | 0 | 0 | 0 | 0 |  |
| fminf | 2,401,667,709 | 0 | 0 | 0 | 0 | 0 |  |
| fmax | 2,403,154,420 | 5,072 | 5,034 | 0 | 38 | 0 |  |
| fmaxf | 2,401,667,709 | 16,205 | 16,130 | 0 | 75 | 0 |  |
