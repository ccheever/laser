# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode311.txt, SHA-256 6c6406ecf76c2e3897a193a7f009322454142932e01e05b5022a7825ac7423d0

**Code Review (No Ratification)**
Remapping `loan_groups` via `std::mem::take` and `positions[id.0 as usize]` correctly handles permutation cycles without mutating in place, matching `f.id` and `visit_calls(&mut f.body, ...)` without altering valid clients when `functions` is a bijection with `FnId`.

**Remaining Bug**
`order_functions` assumes every `loan_groups` key maps uniquely to a live `positions` slot; unmapped IDs default to `FnId(0)` and silently clobber function 0’s ownership metadata. In `elaborate.rs` Pass 3, `fn_by_name.contains_key(&f.name)` re-elaborates duplicate `fn` declarations under the same `FnId`, causing `positions[id]` to collide and misattach or drop `loan_groups`. Guard `positions` with `Option<FnId>` and skip duplicate items in Pass 3.

**Minimal Tests**
1. Conflict test (like `collision`) triggered solely by `expanded == true` (operation/template reordering) on W32/W64, since `narrow` does not reorder on W64.
2. Combined `expanded` + narrowing helper on W32, including a slice loan inside an instantiated operation body.
3. Duplicate `fn` declaration with slice loans verifying function 0’s metadata stays intact.

**Rust Comparison & K Speed**
The benchmark is noisy (loaded machine; identical archives differ 3%; ratios span 0.96–3.26) and asymmetric (Rust adds a 256-byte copy for K-style refusal, while enabling overflow checks). K can speed up while preserving guarantees by: (1) emitting `noalias`/`restrict` for proven-exclusive `edit` slices (`param_passing.rs` omits it); (2) upfront capacity proofs to delete more than 481/2,299 bounds checks; (3) bounds-proved table-driven decimal formatting.
