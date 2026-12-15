# Exact3 scalar math

The reference is rust-lang/libm 0.2.16 with default features, pinned by
Exact3 Cargo.lock. This targets the arm64 macOS answers, including NaN
selection. The game workspace also requests force-soft-floats. It can
differ on exceptional values. See coverage.csv for implementation status.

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

Run here after sourcing the lane environment. Outside a lane set
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `RUST_TREE` (the Exact3
checkout), and `CARGO_TARGET_DIR` under writable scratch storage. Use
the compiler and Exact3 pins in [evidence.json](evidence.json). Set
`LASER_PIN` if testing another compiler. Python 3.9+, Clang with sanitizers,
ar, Node and Rust with Cargo are needed. Cargo runs offline. Cache
libm 0.2.16 and its own locked test dependencies first. If the latter
are in a separate Cargo home, set `LIBM_TEST_HOME` to that directory.
The runner creates temporary workspaces next to CARGO_TARGET_DIR.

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
pair of NaNs. The default check also compares all 2^32 inputs to libm::sqrtf on
optimized native K with exact bits, including NaN payloads.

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
comparison stops the run. No floating tolerance or NaN exception applies.

## Platform comparison

From this directory on Linux x86-64, point SCRATCH at writable storage
and use the following command. Only Python, Rust, the system math library
and cached libm 0.2.16 are needed for this mode.

```sh
CARGO_TARGET_DIR="$SCRATCH/target" ./check.sh platform 200000000 > "$SCRATCH/linux-x86-64.txt"
```

Each row gives the function, input count, differing words, differences
after excluding pairs of NaNs and the first example in hex. An example
contains three generator words, the Rust libm result and the platform
result. Ignore unused arguments. The second word's low bit selects the
cosine in sincos. Use the default rounding mode. The comparison calls
C symbols directly, with rint for roundeven and Rust's platform sin_cos
for the paired result. There is no separate libm answer to compare for
std-only rows. The macOS arm64 measurements in volume.json use the same
inputs and platform dispatch. No Linux measurements were made here.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and boundary generation | 434 |
| Python runner, replay and volume validation | 403 |
| Python adapter and test overlay | 176 |
| JavaScript Wasm drivers | 37 |
| Shell entry | 17 |

The counts exclude data, manifests and generated code. None of these
lines count as K implementation.
