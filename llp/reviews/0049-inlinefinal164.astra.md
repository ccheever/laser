# LLP 0049.019.005, Inline machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/inlinefinal164.txt, SHA-256 2db40787164af7bb467493bb490abf8f999dede89d173974d4e44576ee433aa8

**Remaining expansion limitation.** Both paths repeatedly parse flat loop conditions without charging aggregate work. A 200,000-digit zero-padded comparison bound across 4,096 iterations with indexed labels in both arms scans roughly 819 MB while respecting source, emitted-byte and instruction limits. Parse the comparison once or charge its cost per iteration. Test both paths.

**Confirmed statically.** Malformed helper labels, unmatched frames, source and iteration limits, public flag declarations, nested output reads and dormant helper arms now have explicit rejection checks.

**Proof and performance.** Only `Carry` rejects the matching stale image. Retain the 12-versus-24 witness. `fit` remains unselected. Four unchanged controls establish no speedup. Preserve Rust losses and benchmark independently scheduled second-group pair sums after reproving the reordered segment.
