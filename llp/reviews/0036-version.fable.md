# LLP 0036.004 checked writes, revised trial — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of research, proposals and source excerpts. Dispositions are in LLP 0036.004.
**Input:** Laser-Ranges.CevLgD/panel/version.txt, SHA-256 398193c071fccab0ddb1379211c500994595b7deeaf47ebecd4944da7cac0a74

**Verdict.** Diagnostic only. The guard (n = w, w+k ≤ len) soundly discharges the bounds, cursor and increment checks, and value traps keep their order. Parity is out of reach: Rust word leads ASCII offsets by 30–33% and one of three store loops matches.

**Blockers before timing**
1. No probe arm measures this design. Each hoists `l_7+7 <= UINT32_MAX` into the guard and computes values unchecked; the revision keeps the per-iteration checked add. The cited 2.15→1.52 µs is the dropped memcpy arm. The nearest, `guard8`, gives −13% on CRLF; `early` and `late`, which should bypass the edited loop, scatter 8–15%. Hand-edit the revised shape first; withdraw below 10%.
2. Show matched sites on the real lowering; a temporary for `start+j` matches nothing.

**Ergonomics and safety**
- Emit the fast loop through the same emitter path with only store checks switched, so fuel or later per-iteration effects cannot diverge.
- The direct usize binding is right: in-place collect is an unguaranteed specialization. The grapheme caller still relies on it through `into_iter().map().collect()`, so move it too. Gate on 64-bit with a Rust fallback.
- Roots makes `Ok(0)` mean both zero bodies and refusal. Type the refusal.

**Tests and Rust comparison**
- Sentinel-filled buffers: compare buffer, status and count against scalar and forced profiles for value traps at j = 0, middle and last.
- Roots: per-call cost at 0, 1, 8, 64 and 16,000 bodies, outside the gate.

**Faster K, same guarantees**
- Where verification proves `start+j` cannot overflow (the `text.len-start<8` test), the fast loop has no exits and can vectorize. The probe counted 0 vector stores on every arm; read the assembly.
- ASCII text is read three times: host `is_ascii`, `all_ascii`, the LF scan. Fold the high-bit test into the group loop and hand off to the general scan with history from the previous byte.
