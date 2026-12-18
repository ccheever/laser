# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callerdata171.txt, SHA-256 5958535b3392bd657ac9df5bc8152918c701d9d49988958295a7bd88dbc774cd

- **Rust contract compliance on rejection cases:** Pass. For both rejection paths (`cap = MAX+1` and `used > cap`), `check()` now supplies non-null, disjoint, word-aligned, initialized storage (`a[SIZE]` and `b[MAX+3]`, with `b+1` covering `cap` plus both guard words). The `NULL` nonempty rejection check is properly isolated to `dirty()`, outside the Rust run.
- **Second proof tied to actual parity input:** Pass. `Two.two` witnesses the intermediate state `b` between `mainEntry` and `peer0`, proving `b.mem 512 = some (answer s)`, `b.regs.r 0 = W (answer s)`, `Leaf area peer0 b t`, and `run ... peer0.source.body = .value (parity (answer s))`, tying `peer0`'s portable semantics directly to the actual loaded clamp output.
- **Remaining objections:**
  1. Valid `NULL`/empty (`len = 0`) inputs are claimed supported in Rust comments but never exercised in `check()`.
  2. The valid `cap = MAX` boundary is untested (`cap <= 512` or `MAX+1` only).
  3. End-to-end soundness still depends on external `Clamp.agreement`/`Calls` and `_gold_fit`/`_gold_hit`.
