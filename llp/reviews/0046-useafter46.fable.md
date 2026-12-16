# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/useafter46.txt, SHA-256 9632b91b51c741c959ed0570df18dc893b148cf55eff83783b67c191359d5169

**Verdicts**

| Trial | Decision |
|---|---|
| 0045.001 research | Keep; revise claims |
| 0045.001.000 field membership | Keep; revise before accepting |
| 0046.021 inline + assembly | Withdraw as a performance feature; keep as a test-only composition check |

**What the timings show (right/left)**

- **K's wins are algorithmic.** shipping-graph 0.37–0.38 and typed-graph 0.55–0.57 beat allocation and typed decoding, which the matched Rust walk also avoids.
- **K loses to matched Rust everywhere.** 1.68–1.71 for the ordinary Lean build, 1.37–1.38 inlined, 1.40–1.41 with assembly.
- **Applicability to Ibex is near zero.** ready-graph is 2.0, and the excerpted callers already hold rows and call the check behind cheap pattern guards.
- **Inlining is worth about 20%; assembly is worth nothing.** called-placed is 0.79–0.81, named-placed is 1.03, and `parts` is three bitfield extracts.
- **The noise floor is at least 3%.** placed-replay 0.97–0.98 has differential replay beating trusted with intervals excluding 1, which is implausible in a single linked layout. named-placed is therefore inconclusive.

**Evidence gaps**

- All 113 functions are unique, so the duplicate path and shipping's early return are never timed.
- Inlined variants are uncertified merged copies with all 51 checks forced. No certified-and-inlined cell exists.
- The harness accepts any nonzero `lean_approved` (38 of 74).
- Missing from the packet: 0046.021's malformed-request, recursion and check-latency results, and 0045.001.000's two-spelling proof and native comparison.
- Inlined `cache_use` triples (500 → 1444–1556 bytes) with 57–70 SP references versus 26. The record is not in registers.

**Correctness**

- **Opcode list.** The seven-opcode list and final-byte rule gate JIT matches, yet are hand-written twice (K and `has_cache`) and checked only by a temporary harness. Generate a mask from `OpcodeSpec` beside `TABLE`.
- **Status 5.** It is unreachable, untested and unmapped in `failure`. It exists because the caller cannot see the decoder's contract.
- **`predicates.rs` boundary.** With `i >= 3`, a leading `r.op in (…)` gets a misleading error. A leading bare `x in (…)` appears to index `tokens[start-1]` at zero. Test both or show they are unreachable.
- **Purity.** It is assumed at token level, and nothing fails if `FieldGet` gains effects. Evaluating the receiver once in typed lowering removes the assumption.

**Next for K, and beating Rust**

1. Add the missing arm: a consumer written directly over `TABLE`, like `count_insts`, reading `desc>>8`. It probably reaches parity with no new feature.
2. Export a postcondition on `decode_inst` (`status==0 → 1≤width≤len−pc`), proven once. That deletes the width recheck, the `code[pc-1]` check, status 5 and the fuel counter in every caller. Rust needs `assert!`, inlining luck or `unsafe` for the same.
3. Scalarize inlined records, drop dead fields, and drop the stack canary on `seen` once its indices are proven.
4. Target: matched ≤1.0 in a certified build with only the unknown and truncated checks emitted, plus no-alloc and termination proofs Rust cannot state.
