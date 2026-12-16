# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkdraft60.txt, SHA-256 638e527c4d8fdc941b700960ca505d5b957636ddf1daf440057ee979c38b32a6

### Post-Research Decisions
Dropping the 10-field extension and split blocks in favor of Astra’s invariant, flat-Rust baselines, and Fable’s carried fallthrough is disciplined. However, prioritizing the 6-output EOR block before resolving the 10 residual bounds checks is inverted: 0046.035 already showed guard and boundary overhead dwarfing saved NEON instructions.

### Load-Bearing Gaps & Correctness
**0046.036 (Vector EOR):** Mechanically sound, but isolated. Pricing two EORs inside 0046.037’s loop will be drowned by residual bounds checks and branch costs unless inner-loop guards vanish first.

**0046.037 (Reverse Traversal):**
1. **Validation vs. Proof Gap:** Pre-validating `graph`/`edges` before mutation (which the prototype omits, violating state preservation on error) does not eliminate inner-loop bounds checks because K cannot carry validated-index invariants into the loop.
2. **Pass-1 Invariant Gap:** Astra’s invariant (`incoming == uses | after`) only holds after pass 1. Pass 1 must still detect `incoming`-only changes (e.g., `after == 0`, `uses != 0`) without forcing an extra pass when `uses == 0`, which breaks pass-count parity. The 6-output block design leaves this boundary unspecified.
3. **Comparison Controls:** Comparing flat-graph K to *shipping* Rust conflates flattening `exc_targets`/`succs` with codegen. Conversely, charging K a `Slice[u64]`-to-`Vec<RegSet>` copy (due to "no layout casts") unfairly penalizes K against *optimized* Rust if Rust operates on `Vec<RegSet>` directly.

### Beating Rust & Highest-Value Compiler Improvements
Safe Rust cannot eliminate data-dependent bounds checks on `live_in[s]` and `live_in[h_idx]` across fixed-point passes without `unsafe`. K can beat both shipping and optimized safe Rust with identical guarantees via:
- **From 0046.037 (highest leverage):** *Reusable witnessed-index slices*—validate `graph`/`edges` once in O(n) to produce statically bounded, 4-aligned indices, safely erasing all inner-loop checks—plus *chunked 256-bit views* to eliminate per-word checks and the FFI copy.
- **From 0046.036:** *Parametric bitwise-lane lifting* in Lean and the encoder so vector ALU ops share one proof/decoder, plus *loop-carried vector registers* so exact NEON blocks avoid per-row materialization.
