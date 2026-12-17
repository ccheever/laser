# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/valcode82.txt, SHA-256 311bd314042e2e112b4f2c2853d056e9b57d048e4aa26bc848a365e18bff7428

## Blockers

- **Alias analysis regression.** `compact/fixed.rs` exempts every line beginning with `validated` from earlier-use tracking. Compact lowering deliberately preserves executable calls and assignments with that name. An assignment such as `validated=slots` can therefore escape this check before `slots.fixed_arena()`. Share the contextual clause classifier, including header position, and test an earlier alias that remains live across arena creation. Verify rejection through ownership checking too.
- **Validator visibility.** `validated::resolve` checks leaf structure but omits `v.is_pub` and `v.export_abi`. The RFC explicitly requires a private validator. Reject both and add negative tests. This is a contract violation, although invoking the validator directly does not itself fabricate evidence.
- **External alias coverage remains unproven.** The emitter test checks for a disjointness string. Exercise actual overlapping graph/scratch and scratch/scratch ranges through both exported C and hardware caller adapters. Verify rejection before writes, including partial overlap. The packet establishes no equivalent runtime test for the generated region wrapper.

## Other findings

The successful-edge logic, ordered slot substitution and intersection at joins look sound for the displayed IR. I found no demonstrated wrong-condition acceptance. Make call-bearing statement traversal exhaustive so future IR variants cannot silently bypass checking.

`valid` accepts exception registers above 255. `solve` consequently clears no register for those values. Establish whether this represents a permitted sentinel or malformed input and test against shipping semantics. The transferred verdict guarantees neither register validity nor individual load safety.

## Performance and interpretation

Assuming ratios are shared time divided by comparator time, shared K saves **3.2–3.4%** against repeated validation but loses **1.8–2.1%** against previous K, **1.1–2.2%** against priced Rust and **9.6–10.1%** against specialized Rust. Its roughly 22–23% advantage over original Rust does not establish optimized parity.

Report actual `pass_limit` invocation frequencies. The affordable fast path skips that scan. Separate geometry validation, pricing, scratch verification and boundary costs, and provide paired memory measurements. Match Rust’s early `limit==ALL` rejection.

To beat optimized Rust, specialize the first pass to accumulate nonzero incoming results while computing them, eliminating the preliminary `uses` reduction while retaining complete scratch validation before writes. Benchmark identical changes in Rust and preserve fuel accounting, convergence and invalid-input behavior.
