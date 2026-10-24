# UTF-8 validation contract

[inferred] The orchestrating agent's lane brief, 2026-10-24: `validate(src, n) -> bool`
returns true exactly when `src[0..n]` is well-formed UTF-8 under Unicode
Table 3-7: no overlong encodings, surrogates, values above U+10FFFF, or
truncated sequences. Empty input is valid. The caller supplies `n + 64`
readable bytes; all 64 padding bytes have arbitrary values and must not
change the result. No allocation occurs in the timed validation call.

[inferred] The shared benchmark reports `bytes = n`. Arm (a) reports `n`
on success and Rust's `Utf8Error::valid_up_to()` on error. Arm (b)'s boolean
API and both arm (c) builds expose no stopping position and report `n`
(nominal input bytes, not a claim that every byte was examined). The additional
`b-simdutf-errors` arm reports simdutf's `result.count`: `n` on success,
error position on failure. These positions describe API results, not the
furthest speculative/vector memory read. See the implementations in
[harness/src/lib.rs](harness/src/lib.rs).

[inferred] Timing encloses a calibrated batch of validation calls, with each
input pointer and result black-boxed; nanoseconds are divided by `batch`
for per-call median/min/p90. Calibration chooses the first power of two
reaching 200 µs, capped at 1,048,576 calls, outside reported samples;
I/O, buffer construction, runtime kernel selection, warmup, sorting, JSON,
and any independent checks stay outside. The caller checks readable buffer
size once before entering the unsafe validation boundary. Source: `harness/src/lib.rs`. Throughput on `bytes` is explicitly
nominal for invalid inputs; `bytes_consumed` preserves the early-stop caveat.
The eventual bar remains parity with simdutf on its benchmark inputs plus a
proof ([LLP 0002.003 §3.5](../../llp/0002.003-validated-native-backend.rfc.md#35-where-the-speed-comes-from-and-the-bars));
this scalar S0 baseline supplies neither a proof nor a parity claim.
