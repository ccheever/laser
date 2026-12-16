# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday233.txt, SHA-256 2a2c88e5c7c30cfb68a49ebed367bae99a75c4544d288389ee5125d413c3fb85

**No ratification: none of the seven is ready.** Packet-only review; nothing run.

**Do the two revisions suffice?** As go/no-go probes, yes. As acceptance evidence, no.

- **001:** Slice-length-only is the right first cut. A length never assigned in the loop is invariant, so prove that once from absence of writes, not per edge. Gate: a numeric slowdown threshold fixed beforehand.
- **005:** File removal tests the right thing, but 96/247 is a count. Gate: the same site identities discharged and identical outputs. Blocker: one nested kind cannot carry gp_T, gp_D, gp_Curve, DashFrame and DashSplit; diagnose the rejected DashPiece field first.

**The other five**

- **000:** Rust `wrapping_mul` on Wasm calls `__multi3`, so it is a correctness oracle, not a speed baseline. Faster: inline 64×64→128 when high limbs are provably zero. Gate: no optimization level re-forms the wide multiply.
- **002:** u32+u32 cannot overflow u64, so gate on a deleted check, not an "unchanged executable". Compare with Rust `u64::from(a).checked_add(u64::from(b))`, where LLVM already drops it.
- **003:** The Rust comparison is value-only; Rust typically elides the `a[x % 4]` bounds check, so compare retained checks. Faster: mask for power-of-two `d`. Gate: Lean proof including `d` = 2³²−1.
- **004:** Blocker: the borrow checker covers Rust callers, not the generated unsafe boundary. Empty slices need non-null aligned pointers; a trap under a live `&mut` needs defined poisoning. Gate: Miri over the boundary.
- **014:** Blocker: `q.buf.len` is a type constant, so its conflict with an exclusive view costs code without adding safety. With no alias promise, Rust `&mut` controls get `noalias` and are biased. Gate: `offer` drops its bounds check and `count+=1` overflow check.

**Stopping condition:** one attempt per proposal. Stop when each has a passing positive, a failing mutated negative and cost under threshold. Withdraw at the first wrong word, lost obligation or new Lean assumption. No widening mid-trial.
