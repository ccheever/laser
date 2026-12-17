# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permute98.txt, SHA-256 b863af9f5f3bb3de98661a933e9f6fd5a16a437f1e46e34ba43599b834a44918

**Verdict: revise both. No ratification.**

**Blockers**

1. **`perm` respells a closed table.** Admission is still the modeled ZIP/UZP/TRN/REV/EXT set, and authors now also supply hex words. The post-freeze task must include a map no single instruction realizes (e.g. `[1 0 2 3 4 5 6 7]`), a specific diagnostic for it, and composition through `op`.
2. **The arrangement is stated three times** (operands, map length, word bits). Test each pairwise disagreement, plus:
   - `zip1/uzp1/trn1 .2d`, which share `[0 2]`, with each other's words;
   - `x==y` and `d==x` aliasing;
   - EXT on non-byte lanes;
   - upper-half zeroing on D forms.
3. **Hardware coverage should be exhaustive.** Routing is data-independent, so one all-distinct-byte input per admitted opcode, arrangement and width verifies the whole map. This is the only guard against the same misreading in both the Pilot and Lean tables.
4. **Aliasing at use sites.** `use narrow v3, v3` passes the synthetic distinct-register check but computes the wrong value. Require rejection, and also for a `preserve` range spanning a `use` that writes the register.

**Inlining versus calls**

`use` is expansion. The identical-words decision rule makes its timing vacuous, so it only tests interface checking. Still untested:
- `bl pack_eight` with x30 as a live value;
- shared text;
- two callers with different live sets.

0048.004's revision says "across calls"; it should say "uses".

**Controls**

- **Remainders:** the five sizes leave 0 or 1 frames. Dual-vector K and 4-frame Rust chunks diverge at 4–7, so add 7, 15 and 263.
- **Calibration:** add an A/A arm with identical words on both sides (Rust `global_asm!`) to calibrate the ≤1 rule across 20 uncorrected cells.
- **Drift:** K moved from 64 to 94 ns between series. Compare same-series arms only, on pinned cores.
- **Rust ceiling:** "tuned Rust" already fell about 3× to a reviewer's idea. Add safe Rust written with the halving identity, which LLVM may compile to SHADD. Record flags and linked disassembly. No shipping baseline exists.

**Beating Rust**

Identical three-operation bodies can only tie. A win has to come from elsewhere:
- **No scalar tail:** an overlapped final vector for len ≥ 4, proven by the existing footprint guard.
- **Carried facts:** validated mode and lengths surviving repeated calls, measured at a real K boundary against safe Rust.
