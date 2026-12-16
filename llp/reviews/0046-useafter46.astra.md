# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/useafter46.txt, SHA-256 9632b91b51c741c959ed0570df18dc893b148cf55eff83783b67c191359d5169

## Independent design review

**LLP 0045.001 — Keep as research.** The consumer has a clear ownership model. Input is borrowed, mutation stays local, and the decoder retains responsibility for errors. Continuing after duplicates preserves error precedence. Testing all 14 cache forms, every index and truncation boundaries is strong evidence. Generate cache membership from operand metadata to prevent drift. Explicitly establish the `u32` PC limit and eliminate the unexplained status 5 through a verified decoder postcondition.

**RFC 0045.001.000 — Keep, with revisions.** Direct field membership removes an artificial binding and reads naturally. Restrict expansion to pure projections and make purity an enforced compiler invariant. Token boundaries alone cannot establish that guarantee. Require negative parser tests, formatting round trips, short-circuit and negation tests, and paired proof and native comparisons against the binding. The packet demonstrates successful consumer compilation but leaves those comparisons outstanding. Fix the private-record diagnostic independently.

**RFC 0046.021 — Revise.** The linked-word checks and second-instruction unused-field fault provide convincing evidence that the controls compose. Preserving public sentinels while retaining committed scratch is particularly valuable. Keep the experiment opt-in. Inlining improves the assembly caller by 19–21%, but exact placement loses 2.6–3.5% against portable named inlining. The placed consumer grows from 572 to 1,556 bytes versus called. Withdraw any performance recommendation for exact placement here. Temporary merged sources without certification cannot establish equivalent verification guarantees.

## Rust comparisons

| K variant | Mini | Dashboard |
|---|---:|---:|
| Graph / shipping | 0.379 | 0.368 |
| Graph / ready rows | 2.018 | 1.991 |
| Graph / matched | 1.679 | 1.711 |
| Named / matched | 1.365 | 1.377 |

Shipping pays for reusable rows. Actual initializer callers already inspect those rows and sometimes reject candidates before checking caches. The allocation savings therefore establish little about integrated performance. Matched Rust remains decisively faster. Nine processes, one binary layout, two apps and exclusively distinct real functions limit generalization. Static stack references cannot establish dynamic traffic or peak stack use.

## Most useful next experiment

Prioritize **verified elimination of unused record fields across module boundaries**. Derive a compact width-and-cache descriptor, prove equivalence for every wire, and retain observable failures. Benchmark identical specialized Rust, including a 256-bit seen set, alongside integrated row-preserving implementations. Measure duplicate distributions, stack peaks, code size and paired uncertainty across independent builds.

No parity or adoption finding.
