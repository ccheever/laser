# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/highreview93.txt, SHA-256 ed81417f3016122ef721a20d09d8033b5f68ea0ef038f9388ef63c8c59125412

**Overall:** all four are legibility proposals. None earns a speed claim: matched Rust still wins liveness and no shipping timing exists.

**000 Adjacent bindings: revise, then trial**
- **Must fix:** `let [` matches the indexed-store pattern in `simple` (`s="let"`) and `value(rhs)` runs first; intercept before both. Specify `..+` lexing against `..<` and `+%`. Coverage is thin: `handlers` and `solve` bind `var`, and arm64 `transfer` runs the asm arm.
- **Tests:** Beam identical to hand expansion; `let [i,b]=g[i..+2]` rejected; `i==u32::MAX` traps bounds, not overflow; short `transfer` slices trap identically under the asm arm.

**001 Block offsets: weakest, revise**
- **Must fix:** this is not a pure rewrite. Hand loops are end-anchored (`i=len`, `i-=4`) and `reverse_blocks` is zero-anchored, so they agree only when `len&3==0`; require that as a proved fact. The shift form replaces the linear invariant `i<=len` with shift reasoning, risking proof loss. The generated binding must follow loop clauses that arrive on later rows.
- **Tests:** n=10 hand loop visits 6,2 against 4,0; an invariant naming `i` gets a clear diagnostic; `n` mutated in the body; instructions per row against the down-counting loop; `blocks(n,4)..<m` keeps its meaning.

**002 Literal identity: accept, warning first**
- **Must fix:** it is source-breaking, so inventory harness-generated modules. Reuse the lexer's value routine at full width; never compare saturated values. Decide `010`. `NONE` against `0xffffffff` stays undetected; an exact check belongs after constant resolution.
- **Tests:** `(66,0x42)` and `(0b1000010,6_6)` rejected; `(x,x)` unchanged; distinct oversized literals never reported equal; `(010,8)` against `(010,10)`.

**003 Nominal positions: accept as experiment**
- **Must fix:** "all-ones must survive" is unobservable through a u64 that also signals failure. Without type invariants, conversion facts do not travel, so consumers re-check. The Rust control must use private-field newtypes, strictly stronger here.
- **Tests:** `data=[0,0]`, `values=[ALL]` is valid yet returns the failure value; swapped units fail typing in the harness-generated joint module, where the bug lived; machine code identical to flat; check whether a conversion `ensures` reaches `certify bounds_eliminated`.

**Rust fairness:** enable overflow checks and `panic=abort`; use `as_chunks`, `chunks_exact` and hoisted asserts; add a `get_unchecked` ceiling; share one call boundary; charge or match fuel; report check counts at shipping flags and optimized.

**Where K can win with equal guarantees:**
1. `validated` discharging data-dependent checks (`values[link>>1]`, `incoming[a>>2]`, `edges[k]`) that safe Rust repeats. This needs the open transitive claim.
2. Spec-defined coalescing of adjacent reads into one check; LLVM keeps ascending checks because each panic is distinct.
3. One length-equality fact covering four slices under random-access mutation, where iterators do not apply.

**Research corrections:** samples still write `^ALL` although `~` exists; the `bounds_eliminated` scope is cited but never stated.
