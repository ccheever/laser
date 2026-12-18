# LLP 0049.019.005, Inline machine helpers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryrev165.txt, SHA-256 335d2b4f57d06cf1b61bfe67735b14a98f9b49ea9d7a4529a362c222b01fd109

**Verdict:** A good bounded experiment (opt-in, identical words, withdrawal rule), but narrow. In `fit` it guards two reads of x12, while `stp w11,w12`, `dup v29.4s,w8` and the loop-carried `prior: x8` stay raw.

**Gaps**
- **Dynamic use:** rejecting a return to the same consumer is a freshness rule, stricter than reaching definitions. It forbids loop-invariant captures such as the v31 mask, and contradicts the earlier forward analysis.
- **Dummy use:** a `clobber nzcv` helper containing only `cmp` is a real read, so it passes.
- **View:** `half.w` truncates, and equals `half` only after `b.hi Lretry`. Effect bits merge Xn/Wn, so width rests on the binder alone.
- **Inspection:** carry status under conditional inspection is unspecified.

**Rust:** Extraction cannot change runtime. The two runs' short-fit intervals don't overlap, identical assembly "wins" 2–3%, and 4,096 is parity or loss.

**Route (untested):** cut the x8→x16 recurrence from six adds to one by summing each block off-chain, then reprove with `prefixAt` and Carry.
