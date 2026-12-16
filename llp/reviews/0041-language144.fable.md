# LLP 0041, Final four proposals — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language144.txt, SHA-256 20b7c11f0f9897a60a6d4acd872c43ffc543b26f209dae91c73fbd9063e6924c

# Review of LLP 0041 and its four RFCs

All four may run as bounded trials, though 0041.003 needs a boundary fix first. Nothing in the packet supports adoption, and the verdicts below cover the right to trial only.

## LLP 0041: revise

- **Ordering:** it is asserted, not measured. No port has been replayed against a fixed compiler, and "not attributed" is not "checked".
- **Count:** the 157 are lines beginning with `const`, which misses `pub const`. Recount through the parser and name the Beam corpus.
- **Speed:** no workload shows tuned-Rust parity, and no RFC here touches that.
  - Floats are 4.9–9.1% slower.
  - Music is inconclusive, since the interval spans zero.
  - p99 poll rose about 6%.
  - Integrated Drift regressed 24–30%.
- **Privacy:** evidence artifacts embed local temp paths (`portable.warn`). Strip them before circulating.

## 0041.000 constant checks: trial may run

1. **One scope:** the three stacked scopes contradict each other on byte arithmetic, shift-count width and usize. Collapse them into one normative text first.
2. **usize:** this RFC and 0041.003 each defer usize to the other. Make this one reject usize constants itself.
3. **Evaluator drift:** the root bug was two evaluators diverging. Either evaluate through Pilot's `eval_binop` with a count-range precheck, or add a differential test of const against Pilot, native and wasm32 (exhaustive u8 at unit level, boundaries elsewhere).
4. **Cascade:** a failed const never enters `const_by_name`, so each use cascades, and `float.json` already reports two errors. Test for exactly one diagnostic per bad declaration.
5. **Tests:**
   - `-(-(2147483648))`, `MIN/-1`, `MIN%-1`
   - `1<<31` in i32
   - u64 maximum squared
   - an old warm cache entry
   - one-module-edit build time

## 0041.001 floating constants: trial may run narrowed

This has the weakest case of the four.

1. **Spelling check:** it must read source text, because `Expr::Float` holds only the f64. Specify a correctly rounded binary32 re-parse from the span, covering underscores and exponents.
2. **Locals:** the const becomes stricter than a local, so a rejected author moves to a local and silently gets the double-rounded bits. Count affected spellings among existing K literals and the 322 Rust initializers, and lint locals if the count is nonzero.
3. **Sharing:** `restrict_interface` clears constants, so sharing is file-local, yet CELL is `pub`. Report how many of the 150 are cross-file. Make the trial private-only, which removes the Beam import surface and the public-hash change.
4. **Coverage:** Rust uses are `CELL * CELL` and `FIELD + 0.5`, and 149 of 471 initializers are not simple. State the uncovered share.
5. **Missing alternative:** compare a private zero-argument helper against a local and a const, by instructions and edit sites.
6. **Tests:**
   - hash by bits (−0.0 against 0.0, same decimal at both widths)
   - `1.1754943508222875e-38`
   - f64 `1e999`, which the local path appears to accept
   - a contract verdict identical to the literal form, or rejected
   - wasm32 bits

## 0041.002 import diagnostics: trial may run

This is the lowest-risk of the four.

1. **Cascade:** a rejected symbol yields LSR0203, then LSR0102 at each call, and likely LSR0202 as unused. The "one diagnostic" keep test fails unless those are suppressed.
2. **Determinism:** output must not depend on cache state. A generic fallback on an interface-only path would make diagnostics nondeterministic, so require identical text cold and warm.
3. **Privacy:** a public function whose signature names a private record must leak no name in text or JSON.
4. **Beam baseline:** the visible code drops `import_errors` when `k` is false. Capture Beam output before claiming it is unchanged.
5. **Cases:** add slice-result and Unit. The scalar-facade hint should mention repeated-work cost, as with the GameSip halves.

## 0041.003 portable width: revise before trial

Blocking is the right fail-closed choice, but blocking the spelling is not the boundary.

1. **Implicit usize:** enumerate every implicit producer: slice lengths, indices, ranges, builtins and inferred locals. If `let n=len(s)` yields usize, `n+1` still reaches the emitter's u64 helpers and Pilot's 64-bit model. Reject or convert there, or assert Usize unreachable in the emitter.
2. **Platform evidence:** the `width.lsrk` failure is a Darwin typedef identity (`unsigned long` against `unsigned long long`) and would compile on Linux LP64. Add Linux arm64, x86-64 and wasm32 runs before generalizing.
3. **Consumers:** "no in-tree consumer" must come from the resolver, not a text search.
4. **ABI:** the u64 repair changes exported headers from `size_t`. Test that the host conversion refuses rather than truncates.

## Before parallel porting

Yes, one improvement should come first: root-cause the integrated Drift regression on one subsystem. Likely suspects are per-call marshalling, record materialization and row copies. Fan-out multiplies exactly that boundary pattern, and faster kernels did not offset it.

The trap path also still loses the exact charge. Each handoff should list that as an explicit non-parity case.
