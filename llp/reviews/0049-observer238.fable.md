# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observer238.txt, SHA-256 33e171dba70d1574de99010b08d0b17b22527ccade2df446a151284f197c6f69

Packet-only draft review; nothing was run.

**Blockers**

1. **Value scope changes the caller contract.** Skipped-path access to `dst[i]` needs cells strict Repair never touched to be initialized and stable. Make these theorem hypotheses and report fields.
2. **Sample rule is ambiguous.** A load must resolve to its root's current cell; only unsubstituted calls get fresh samples, or differing read sequences can unify positionally.
3. **Refusal.** Budget exhaustion or incomplete normalization must refuse; accept only by kernel reduction. Refuse a value image under strict selection.
4. **No predeclared pass criterion or noise floor.**

**Rust comparison**

Thin's 6× gap is probably vector width, not calls; a single-index scalar walk cannot close it. Add scalar-pinned Rust alongside production Rust, behind the same `extern "C"` out-pointer signature. Only there do guarantees match: safe Rust checks disjointness that K assumes.

**Beating Rust**

- **Repair:** LLVM on NEON is unlikely to introduce the unconditional same-value store. Branchless K on dense unpredictable input is the headline hypothesis.
- **Lift:** admit bottom-tested loops, one down-counter and post-index addressing; these are progress obligations, not value ones.

**Advice**

- **Mixed BL:** say whether retained procedures may be called more often than in the source; test flags across retained `bl mix`.
- **Generality:** it suffices for a first experiment only if the frozen-compiler transfer uses an unseen third kernel.
