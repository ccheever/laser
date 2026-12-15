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
RUSTUP_TOOLCHAIN identify the tools and reference. The actual compiler
pin and rustc version are in [evidence.json](evidence.json). Set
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
It requires the adapter to pass the same number of unit tests as
the local harvest, including platform-specific cases.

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
128 inputs per test to stay within Pilot's fuel limit. The two native
builds and Wasm check the same longer stream against Rust. The driver
sends three input words and the result to Wasm in bounded batches.
Each run starts SplitMix64 at 0x12480016. Three quarters of samples
use uniform words. One quarter concentrate magnitudes near 1. A failed
comparison stops the run. All non-NaNs require exact agreement.

## Mutation checks

The default command replays the six previously missed audit edits
in [audit.tsv](oracle/audit.tsv), as well as one mutation per public
entry. Guards whose branches can round to the same word have separate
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
six changes to intermediate values and decisions. These include the
coefficient and seed changes that can disappear under final rounding.
Equivalent cases are in [mutation-survivors.tsv](mutation-survivors.tsv).
[guards.tsv](oracle/guards.tsv), [recheck.tsv](oracle/recheck.tsv) and
[intermediates.tsv](oracle/intermediates.tsv) refer to K source lines.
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
| Rust oracle and boundary generation | 640 |
| Python runner, replay, mutations and volume validation | 703 |
| Python adapter and test overlay | 183 |
| JavaScript Wasm drivers | 37 |
| Private K tests | 68 |
| Shell entry | 23 |

The counts exclude data, manifests and generated code. None of these
lines count as K implementation.
