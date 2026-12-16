# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsstudy58.txt, SHA-256 2480f4b99f0980fc34a41811c7c9cb84f73a09897f4c0879fa7692371af344e7

**Position:** the packet does not yet support a win over shipping Rust.

**Rust comparison**
- An indirect call on each side handicaps shipping Rust, which inlines. Only the integrated arm against the untouched Cargo build counts; the unchanged rebuild is the noise floor.
- LLVM probably emits NEON here: about six vector operations and eight loads. Scalar BIC with eight x results needs 16 loads and 12 operations, so it likely loses. Check the shipping disassembly.
- `normal_out` and `exc_out` are loop temporaries, not rows. Passing them as views forces spills, repeating the 0046.028 conversion loss.
- `RegSet` lacks `repr(transparent)`; `Option<usize>` successors and `(usize, u16)` targets have unspecified layout. Borrowing them is the private layout assumption the packet rejects.

**Strongest design**
- Views: `live_in[s0]`, `live_in[s1]`, `exc`, `defs[i]`, `uses[i]`, plus a shared empty row for missing successors. Self-loops make overlap real, so write-back must stay outside.
- Inline only. Eight results cannot cross AAPCS64 without a result buffer, a write that may alias a view.
- K can beat Rust with identical sets, order and termination only by specializing: a one-word body guarded by `num_regs ≤ 64` (with a checked `all_below` invariant) and a body without `exc` for uncovered rows. Give Rust the same variants.

**Model failure modes**
- `results.length == arity`, `outputs.length == arity`, the single `base` and the single `loads` mask all break.
- `agree` quantifies over words, not guards. Require every guard before any load, a deterministic status when several views are short, and a mutation test deleting each guard.
- Six bases, eight results and temporaries exceed x0–x15 unless bases die at their last load.

**Evidence and costs**
- Kill criterion first: the kernel's share of `compute_liveness` and of emission.
- Per-operand edge counts, a register-count histogram, each view short alone, high-register and synthetic exception controls, byte-identical C.
- Report Lean time and certificate bytes per instantiated shape; the views × kinds × prefixes space is combinatorial.
