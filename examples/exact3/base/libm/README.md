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
