# LLP 0038, Classifying the input — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the class scanner, checked and iterator Rust controls, Lean boundary, tests and measurements. LLP 0038 records the outcomes.
**Input:** Laser-Classes.uiZgey/panel/classes.txt, SHA-256 d14648b2e772d7df11d09323c78a132abadaa8362181600b189690f7206088e1

**Verdict: revise.** Keep the shared class table and let the port continue as an experiment. The scanner has not earned the win attributed to it. Defer language features.

1. **The win is the table, not the scanner.**
   - At tokens, the only scanner-isolated stage, K vs flat is unresolved and leans slower (thai +5.9/+6.1, marks +6.5/+4.1).
   - The downstream "vs table only" arrows (−14 to −23% on lines) are confounded. The arm script patches only `adapter.rs.in`, so flat keeps the old CSS lookup while K, aligned and free get the `tailor.rs.in` change.
   - Free vs ship is −32 to −68%, so the table is a pure-Rust improvement. Add a flat-plus-CSS-table arm.

2. **Neither Rust arm is best-effort Rust.**
   - Aligned copies K's shape: u64 rows, single-element `resolve` calls, strict re-decode of a valid `&str`. Aligned vs free (+40–56%) prices that design.
   - K vs aligned (+9–12%) is a code-generation gap. The plugin leaves +5–10% across only 62 calls, so it is not boundary cost.
   - Free loses the ASCII rows only because the byte bypass, which is Rust, was withheld. Add free plus bypass.
   - K vs aligned is positive in nearly every row, so "open" is not parity. With the plugin, K is slower than shipping on kana tokens (+10.8/+12.1).

3. **Unexplained synchronous regression.**
   - Sparse public is +16.1/+13.1 vs prior K and +9.5/+8.7 vs free, but about +1 vs aligned, so the cause is adapter-side.
   - The old code called `due()` for every scalar. The new synchronous path has no `charge!` and settles `count − 1` per window.
   - `n = 1 + min(63, work.uninterrupted())` may also shrink windows there; that is a guess.
   - The unwind test sets `can_wait_for_shaping = true` only. Add a synchronous charge-parity test and explain this row before any parity claim.

4. **The proof covers the wrong obligation.**
   - Scan-ahead is sound only if `token_action(ID, w) = token_action(NS, w)` for every word. Theorem `cj` proves two constant returns instead. The domain is finite, so prove the real property.
   - `result <= rows.len` is safety only, as the two surviving wrong builds show.
   - Zero conflates empty input, oversize, malformed and bad table. Use a distinct sentinel.
   - Name the three unverified functions.

5. **Faster K with every check kept.**
   - Hoist the loop-invariant `data.len<4352` and delete the dead `slot>=65536` (page is a byte). One index check remains.
   - Add an in-loop fast path for ASCII bytes and non-special classes.
   - Emit one action byte per scalar and zip with `char_indices` in Rust. Scratch drops from 512 to 64 bytes, `from_u32` and `len_utf8` go away, and lockstep exhaustion becomes an independent check on K's decode.
   - If `fuel` is counted per iteration, charge the static bound once.
   - The strict decoder is now duplicated from LLP 0036. Make it a shared K library function. A host-validated UTF-8 slice type is the one language candidate; defer it until decode is measured as the bottleneck.

**Memory.** Heap and allocation counts are identical across prior, K and aligned. Future sizes for tokens and job, which cover the changed async function, are unmeasured (0). The +46,848 static bytes are absent from the metrics.

**Limits.** The fixtures are reused screening inputs with no holdout, and `strict` is always false in the timed runs.
