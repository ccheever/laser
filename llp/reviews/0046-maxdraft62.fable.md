# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/maxdraft62.txt, SHA-256 47e05eca5adf68846b41dd939dc2bd219b59c9d3f3c6ec430461af00656923b8

**Basis:** this packet only; linked files unread. These are recommendations, not ratification.

## Index

- **.040 — Revise.** Add a guarantee column and name the trusted base (ISA model, decoder, image reader, Clang, linker). State that sub-function regions inside Clang-compiled code are check-only; only whole assembler units are constructible.
- **.000 — Narrow.** Allow two hard body forms: whole function or out-of-line leaf. "Delegate a named region" and "partially constrained" become post-link predicates (.007) with no promise the toolchain can make them hold.
- **.001 — Split.** Ship layouts plus borrowed, stack and arena providers; defer allocator specialization and NUMA. Add a provider fact "zeroed since reset" so `solve`'s O(n) preflight can be erased.
- **.002 — Proceed first.** Have the validator also emit fallthrough run lengths as a fact, so runs become counted loops with no per-row graph loads. State that `edit incoming/after` never invalidates graph facts.
- **.003 — Proceed, revise.** Bind whole registers to pairs, not four tied u64 lanes, and type `m` and `diff` as pairs. In the listing Clang carries `x8 / q2 / x22` (lanes 1–2 paired at 314), against the block's {0,1},{2,3} map. That costs four transfers in (334–340) and six out (364–378) around six selected words.
- **.004 — Proceed, leaf only.** Make the first leaf one fallthrough run with a count, called once per run. Pre-charge fuel for the trip count before entry, or the body is not equivalent to a `fuel` function. Defer joins and tables until the leaf wins.
- **.005 — Cut hard.** Admit only instructions present in a measured winning body. Defer floating point, atomics, devices and x86-64 until an Arm64 exact body beats portable K.
- **.006 — Proceed, leaf slice.** Start with a zero-frame AAPCS64 leaf on x0–15 and v0–7. Charge the caller's shuffle and `bl`, and publish the break-even run length.
- **.007 — Proceed.** Declare the dependency on .005's decoder. Request no folding or veneers for selected symbols, then verify. Importing observed Clang schedules is the right substitute for a backend.
- **.008 — Proceed late, budget now.** Replace "aim for zero" with numbers: ordinary-build delta, strict fresh seconds, peak memory, retained-byte quota.
- **.009 — Run first, revise most.** See the next section.

## Rust comparisons challenged

- **Shipping:** "19% less" is against a rebuild with a different representation, so it shows nothing about the language.
- **Tuned:** it "avoids conversion and preflight", so the boundary and possibly the guarantees differ. Label every Rust candidate safe or `unsafe`, validating or trusting. Match or charge K's fuel, zero-preflight and u32 conversion.
- **Carry:** it gained 42–43% in Rust and 25–28% in K. Report absolute ns/row. Part of the gap is visible lowering tax: the transfers, the repeated `cmp w25,#4` (324, 384) and a stack reload (2f4).
- **Criterion:** "upper 95% ratio ≤ 1" proves non-inferiority, not a win, and "primary comparator" is undefined.
- **Toolchain:** same LLVM "where available" is a confound. Make it mandatory or report it per row.
- **Missing control:** Rust with compact indices, native sets, carry and first-use accumulation must be in the table before any timing.

## Where K can win with equal guarantees

Safe Rust already drops checks on affine runs through iterators, so expect a tie there. K's edge is elsewhere:

1. **Data-dependent indices:** `a`, `b` and `h` are checked once per loan, where safe Rust rechecks every use.
2. **Repeat solves:** zeroed-provider and validated-view facts remove the preflight.
3. **Exact leaf:** K's carries a proof, where Rust's `asm!` is unsafe and unverified.

If Rust needs `unsafe` to match, score it as lacking the guarantee.

## Conflicts and omissions

1. **Fatal: no realization rule for regions.** Inline asm lets Clang choose the entry state, which is the observed failure; an assembler unit forces a call. Pick one per form.
2. **Fatal: fuel and trap semantics inside exact bodies are unspecified.**
3. **Resource cycle between .001 and .006.** Let .006 own stack, .001 own scratch, with one aggregator.
4. **Ordering.** .009 is listed last but gates everything. Suggested order: .009 → .002/.003 → minimal .005 → .004/.006 leaf → .007 → general .000 → .001 → .008.
5. **Scope.** At full scope, .004 to .007 together are a backend minus instruction selection. The fence should be that the compiler transcribes and checks words written by the author or observed from Clang, and never chooses instructions or registers for K. The system assembler encodes and the linker places.

## Decisive tests

1. **Identity:** call one reference run leaf from both Rust and K. The K-requested linked graph must equal it word for word, with equal dynamic instructions per row, and all five .007 mutations rejected.
2. **Portable route:** a linked fallthrough row has zero guards, zero lane transfers and zero stack accesses, with instructions per row at or below safe Rust.
3. **Win:** preregister a margin (for example upper 95% ratio ≤ 0.97) against equal-guarantee Rust and ≤ 1.00 against the unsafe ceiling. Require it on both apps and both placements, with validation charged at the real call frequency.
4. **Opt-out:** with selection off, the same oracle passes, no assembler or prover process is spawned, and no bytes are retained.
5. **Economics:** an unrelated edit causes zero proof reruns and zero assembler runs; a selected-body edit reruns only that body's claims.
