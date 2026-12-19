# LLP 0049.010.000, Check a guarantee through a K call — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/last189.txt, SHA-256 668994424decc49fdb5768e2035876c2d9a4d4066e7fd42ea613c8681786877d

**Keep experimentally.** No remaining correctness blocker identified for freshly elaborated K.

- Cached heights correctly charge deeper diamond paths. Previously admitted dependencies are safe to reuse as roots.
- Contract copies receive private `static` linkage.
- Missing clause origins are tolerated. Incomplete source maps still fail graph validation.
- Indexed worker results preserve input order, although the excerpt omits final error collection.
- Rollback now exercises an admitted helper before failure and checks that earlier site IDs survive unchanged.

The height regression test covers both caller orders. Keep production Rust unchanged.
