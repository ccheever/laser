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

## Lexing

[observed] The token oracle builds the unmodified private lex.rs as a
test module. 1,686 streams matched token kinds, order, cooked bytes,
lines and spans or refusal spans. The public oracle below checks complete
diagnostics. Two direct K tests passed on three arms. Lean approved
282/424 sites with the probe and retained 142. Initial checks rejected a
shared cursor field alongside an exclusive argument (LSR1003). Taking a
scalar record snapshot first worked. The arena runtime is gated out in
laser-emit-c/src/rt_h.rs under LASER_FREESTANDING. Indexed columns in a
borrowed region work on both targets. K owns the reservation and stack
cursors. The Unicode table is offline character property data from
the reference toolchain. K does the search and all decoding.

[observed] oracle/lexer.sh uses a 43-byte template function. K reserves
3,283 bytes of scratch per call. Rust grows a Vec and individual Strings.
The timed Rust arm omits the boundary UTF-8 check and both include drop.
Raw ns per 10,000 calls in the order Rust, K, Rust repeat follow.

```
3784584 2806667 3577417
3291708 2741042 3422708
3352875 2640084 2554625
3452917 2649917 3440250
3416667 2663500 3464709
2924750 2431875 2992000
```

[inferred] K was faster in the first comparison across these six
pairs, with one reversal against the repeat. The allocation strategies
differ and this omits policy and output. No adoption conclusion.
Keep the existing syntax and check the full path before proposing changes.

## Expression helpers

[observed] A three-arm test checks optional access, nested template
concatenation, a nested destructuring target and the unsigned shift
grammar. A fixed 32-word stack covers the reference's 64 levels because
each nested expression charges an atom and expression. The cooked span
can be reused for a successful constant since only string tokens in
that grammar contribute bytes. No recursive calls or extra allocation.
Measure these private helpers in admission below. They do not provide
a separately usable admission result.
