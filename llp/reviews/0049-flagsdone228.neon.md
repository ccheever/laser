# LLP 0049.017.012.000, Selecting values across decisions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/flagsdone228.txt, SHA-256 6be6c910eea9c147a2c5ff31696665046f3cb26dfbe17caba77b49cd668fcdc8

**Correctness & Limits**
No code blockers vs `7c966ffe9`.
- **Lean:** `Decision.apply` is shared by `machineWith`/`explore`, starts `.unset` at entry and loop cuts, captures operands before writes, clips `csel` results, and blocks post-output decisions. `E.narrow`/`machineValue` project arbitrary upper halves to 32 bits (`compareLow` confirms Z-flag equivalence). `decodeDecision` fixes all non-operand bits, validated by independent `llvm-mc` positive/negative fixtures. `MathOp.rightZeroIdentity` explicitly lists `+`, `-`, `^`, `|` with `E.combine_eval`.
- **Rust:** `decision::State::enter` rejects simultaneous flag reads/writes. `check_paths` tracks `Missing`/`Fresh`/`Split` per path, resets on helper entry, unwinds innermost-first on `leave`, and charges symbolic forks to the 1024-step budget.
- **Gate:** Complete the post-audit replay on this commit.
- **Limits:** 32-bit `cmp`/`csel` (`eq`/`ne`), `w0..w15` (`wzr` source), no flags across loop cuts.

**Rust Comparisons & Beating Rust**
`weight` cuts 50%-mixed reader time ~9x vs branching K, beats `total` (0.57–0.79x at n≥256), and matches `scalar` Rust (~1.0x), with ~5–10% regression at 100% (n=4096). Yet it trails auto-vectorized `iterator`/`indexed` Rust (2.8–3.7x reader, 1.6–1.8x chain) and `fused` Rust (1.6–2.0x). Without a shipping counterpart, unrestricted Rust must remain the primary baseline; `scalar` Rust only isolates branchless scheduling.

To beat Rust with the same guarantees:
1. Prove wrapping-addition reassociation for multi-accumulator unrolling (exact tails, preserved read order) to beat scalar Rust.
2. Extend the Lean model to verified NEON lane reductions (`cmeq`/`bic`/`addv`) to beat vectorized Rust.
3. Prove writer+reader fusion to remove the intermediate pass.

No ratification.
