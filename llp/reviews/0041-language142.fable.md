# LLP 0041, Research and three proposals, first review — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language142.txt, SHA-256 287866925ce3e7fafe083f7b1fc03baa802a566fbdcacbcaace83f407c0d176a

# Design review: LLP 0041 and RFCs 0041.000–002

Review from the packet only; nothing was run. The three RFCs are small and 000 fixes a real hole, but the packet does not support the LLP's ordering claim, and 001's evidence is weak.

## LLP 0041

- **Ordering is unsupported.** Every cited port failure concerns publication order, credits, traps or performance; none came from a constant. Nobody has counted how many of the 157 existing constants the old masking changes. Run that replay first.
- **Probes show acceptance, not wrong answers.** `before/*.json` records `ok:true` only: no returned value, no Pilot or native run, no "after". `lean_total_sites: 0` on `4294967295+1` means no overflow obligation existed.
- **The probe script is fragile.** `probe.sh` needs bash (`<<<`) without a shebang, dies on unset `$T`, and never creates `language/repro`.
- **Parity is not shown.** Headline wins are against shipping Rust. Against tuned Rust nothing cleared: floats +4.9% and +9.1%, music inconclusive, Drift 24% and 30% worse integrated. The Decision should say so.

## 0041.000 — revise, then trial first

1. **Shift counts.** Masking `1<<32` to 1 swaps one silent answer (0) for another. It also arguably "moves a valid existing constant", which the RFC's own rule forbids. Reject counts at or above the width, or define "valid".
2. **`usize`.** The evaluator and Pilot treat it as 64-bit, and wasm32 is a target. State the width rule and whether hashes become target-dependent.
3. **Hole-typed constants.** The `cty == Ty::Hole` path adopts the use-site type. Say where those are checked.
4. **Missing probes.** The evaluator excerpt shows worse cases than the ten tested:
   - `const B: u8 = A` with `A: u64` (identifier values are not even masked);
   - `u32 = true`, `f64 = 3` and `u32 = b'a'`;
   - an unused `f64 = true`, since `mismatch.json` fails only at the use on line 5.
5. **Keep test.** Replace "all earlier uses accounted for" with a before/after table of every changed constant. Add a differential property test: at each width, the constant result equals Pilot and native, and is rejected exactly when Pilot traps.
6. **Stale cache.** Test that artifacts built by the old evaluator cannot survive.

## 0041.001 — revise; not yet justified

1. **Evidence.** In `geometry.lsrk` the repeated values are `zero`, `one`, `two` and `half`; `far`, `band`, `minimum` and `full` each appear once. The excerpted `binary_operands` lowers a right-hand literal at its peer's type, so `x>0.0` may already work. The missing arm is the file rewritten with inline literals on the current compiler, then a count of what remains.
2. **Scope.** `restrict_interface` clears constants, so a value shared by geometry and turn stays duplicated. `pub` float constants would reach Beam through `extract_interface`; decide that rather than "check separately".
3. **Correctness.** Decimal to f64 to f32 rounds twice, where a Rust f32 literal rounds once. The oracle must be equal Rust on halfway cases, not only K locals. Diagnose nonzero literals that round to zero.
4. **Keep test.** Require byte-identical generated C against the typed-local version, and hashes that distinguish 0.0 from −0.0 and f32 from f64.

## 0041.002 — revise lightly; cheapest and independent

1. **Privacy conflict.** "Identify the first unsupported component" contradicts "never list private names" when that component is a non-exported record. Report position and kind, not the name.
2. **Cache determinism.** In-memory-only context means warm builds (cached interface) and cold builds can print different diagnostics. Define the fallback and test both.
3. **Missing cases.** Add unit result (the filter requires a scalar return), slice result, sum and projected parameter. Importing a record or constant by name still says "does not export", which is the redeclare mistake the RFC cites.
4. **Keep test.** Turn "one diagnostic" into a golden-output test.

## What should precede parallel porting

Two things matter more than any of these RFCs, and neither blocks trialling them alongside:

- **Parity harness per subsystem.** Use the same algorithm in tuned Rust, a pre-registered clearing rule, integrated measurement, and code size and stack. Parallel ports otherwise multiply work that fails the ship gate.
- **Differential trace oracle.** Compare Pilot, native and the Rust host on refusal, cancel, retry and trap. The LLP records a real Pilot/native disagreement after a trap and a lost charge; that is the observed "verified but wrong answer" class.

Also baseline full and incremental build time. The LLP admits none exists, so the subsecond goal cannot be protected.
