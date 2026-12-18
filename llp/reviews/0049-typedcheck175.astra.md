# LLP 0049.017.010.001, Typed edit equations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/typedcheck175.txt, SHA-256 f4ec78c7aaa966d8d46020d63caddea6dad896ca4a04df2229757130479d7579

**Vacuous admissibility.** `admits modes0 0 shape0 f` holds even for a provider that always traps. Slot 0 is `.bytes`, so `borrows` is impossible. Both concrete proofs correctly use 1. Require a unique `.words` slot at `j` outside the implication.

**Retry coverage.** `Row.count` forces zero on failure. An admissible `Boundary` provider returning `[0,1,2,7,0]` with unchanged heap cannot satisfy `mid` after first success. A mutant checking `second.status != 0 and second.count == 0` could therefore pass `retry` while continuing incorrectly. Model count independently and derive the zero-on-failure law from `Scan`.

**Trap history.** With empty code and one writable word, `pcs[0]=1` followed by `return code.len-1` and immediate underflow both yield `none`. Retain the failing frame if comparing pre-trap effects.

I found no result mismatch in the supplied closed equations.

**Rust.** `limited` matches the capacity cutoff. `advancing` takes 10.1–14.1% longer across all four workloads, with every reported interval above parity. The ABI-matched comparison independently favors Rust by 9.2–12.4%. Keep Rust in production.
