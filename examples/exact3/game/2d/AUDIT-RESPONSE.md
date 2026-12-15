# Response to the fourth independent game/2d audit

The coordinator confirmed every complete row, including atlas.rs.
The independent verdict was VERIFIED WITH GAPS. The reviewer matched
the original 255 release Wasm tests and 3,060,406 additional Rust
comparisons at 335a4d45. A host linker failure prevented independent
native and integrated reproduction. [The report](REPORT.md) separates
that result from the local verification. The earlier responses remain
in history at 45fc6467b, bd6fabd56 and b44ad1d7a.

## G1. Native test link

The audit host failed at the native link with an unknown
`arm64e.x1-macos` architecture in the SDK's libSystem.tbd. Changing
SDKROOT did not help there. In the refreshed lane environment
`ld64.lld --version` reported Homebrew LLD 22.1.8. A single-test probe
linked and passed all three arms. So did the joined suite, 257/257.
On Darwin the full run now records the version available on PATH
when present. This is environment information, not proof of which
executable another host uses. The gate requires native linking and
all arms. There is no Wasm-only fallback or SDK path in the script.

## G2. Checked pixel offset, mutation M4

The mutation can change an answer with **zero bytes allocated for
pixels**. In standalone unchecked release, width and height 2^31
give 2^62 pixels. The byte product wraps to zero. The original
constructor accepts a 1×1 grid and an empty vector. With cell 3
the wide pixel offset is 3×2^62. Cell 4 reaches 2^64 exactly. Rust
wraps its u32 pixel arithmetic and attempts to read bytes 0 through
3 in both cases. K returns the end-index error and the wrapper gives
the identical panic text. In checked builds the constructor fails
before the pixel lookup. game/Cargo.toml explicitly checks overflow
in its release profile. The [profile oracle](oracle/atlas_profiles.rs)
also tests plain rustc -O, which exercises the unchecked path.

I added [the boundary case](oracle/colour_wrap.lsrk) and tested the
reviewer's exact operator edit. The original passed. The mutant
reported overflow at 18446744073709551616 on Pilot, and both native
arms returned trap status 2. The focused release Wasm replay exited
1 with “Error: laser_test_g2_colour_wrap”. The full check repeats
M4 as an isolated negative control on every run. It requires the
specific test, overflow and value on Pilot and trap status on both
native arms. A link error cannot satisfy it. The 283 ordinary seeds
still require explicit false results. No production arithmetic changed.

## G3. Conditional UV fallback, fault F1

An adapter could use all four output words in a comparison and then
return Rust's result whenever they differed. The [new driver](oracle/adapter/encode_flow.py)
compiles the actual overlaid encode.rs, the generated constants and
the original encode.rs side by side. In the isolated binding only,
after a successful native call, it flips one low bit in one output
coordinate. Each call must reach exactly the named binding. Three
rectangles, four flip combinations and four coordinates give 48
substitutions. All unchanged inputs must also agree with Rust.

The [seeded wrapper](oracle/adapter/encode_flow.rs) returns K's array
when its bits equal Rust's and falls back to Rust otherwise. It must
miss all 48 changes. I separately replaced the live return with F1 in
scratch. The driver exited 1 with “uv did not propagate g2_uv at
[1, 2, 3, 4], flip=[false, false], slot=Some(0)”.

The driver also changes each of 48 payload bytes, all 32 packed-word
bits individually and three alpha acceptance results. This covers
all four nonconstant encode wrappers. The earlier dynamic probes
cover sort rekeying, the two HUD validators, anchor placement and
atlas colour. Substituting results proves influence for these tested
inputs only. Elsewhere the bypass checks, MIR use checks and per-case
traces cannot rule out every possible conditional fallback.

## Providers and remaining work

The base copy is identical to the newest snapshot 007 and to 005
and 006. I refreshed all 22 differing provider files, including
the nine paths named by the reviewer. None enters the joined K
program. All 196 copies then matched their providers.

The actual picture-wait Cargo example now uses the K startup sequence
and registration choice. The original page is a separate native
oracle. Both ready and waiting configurations also returned 1 in an
optimized side-by-side run. Rust retains the asset catalogue and
record API, the live engine instances and the captured renderer loan.
The row stays partial. See [the blockers](BLOCKERS.md) for the other
remaining owners.

## Reproduction after the fixes

The clean local run at 7dbb37e7b7 with compiler 3214567e exited
zero. The archive manifest stayed unchanged across the Rust-free
build and full run. The 257 primary tests, 94 captured tests and 269
combined unoptimized Wasm tests passed. Both original packages and
the ready and waiting page probes passed with a device available.
See [the evidence](evidence.json) for per-command exits and hashes.
Rung 4 assignments remain with the coordinator.
