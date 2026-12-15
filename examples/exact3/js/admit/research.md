# JS admission port

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-14

## Measurement plan

Compare native release builds on this shared machine. Rotate Rust, K,
Rust repeat, compare paired median elapsed changes and their spread.
First measure strict passage on four prebuilt reports. Primary workloads
are a full admitted module with probes and grants, a dependency needing
multiple rewrites and a module refused during lexing. Include fresh
buffers and report construction. Require a clear win on each for adoption,
including downstream costs. These baselines alone cannot establish parity.
No reviewers permitted by the lane brief. Astra 6.3, Fable and Neon seats
remain open. All assessments here are the author's.

## Predicates

[observed] oracle/thin.sh compared both predicates on four reports,
ran the unwrapped trap assertion on three native/Pilot arms and Wasm,
and rejected accepting one trap (0/1). Lean approved 3/3. No heap
allocation on either side of the predicate. Times in ns per 500,000
calls, Rust / K / Rust repeat, include K FFI and status handling.

```
177292 349875 190916
175125 348208 169375
160375 347166 177833
177167 344500 176416
177250 349417 177166
184042 356292 177166
```

[inferred] K took roughly twice as long. Inline Rust and the extra
foreign call make this weak evidence about the predicate itself. The
syntax needs no change. Keep counts with the full report in K.

[observed] Initial archive creation failed with "ar: illegal option -- D".
Compile emitted C directly. System rustc 1.97 gave "error[E0514]: found
crate exact_js_admit compiled by an incompatible version of rustc".
Resolve rustc from the reference directory (1.100.1).
