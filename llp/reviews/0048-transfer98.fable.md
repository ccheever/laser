# LLP 0048, Language design — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer98.txt, SHA-256 2ef037c971af6dcc03a4dac1f879cab1bb5cc5387f0fdef917b46395ced23742

**0048.004: keep, narrowed.** Packed and flat give identical words and hashes on a frozen, independent, unrelated task, meeting the extraction rule. Call it checked inline expansion: no call, no size saving. `reject.py` covers four cases; join inputs, forbidden registers, expansion bound and branch-into-program remain unshown.

**0048.005: revise; withdraw parity.** Maps transferred, but base words needed frozen source; list them by shape. Its own rule excludes parity: K/neon upper bounds exceed one at 7, 263 and 1024 (2.7 at 7). Tiles tie the zip+ST2 twin, trail LD4 by up to 1.34, and the initial schedule loses up to 1.78 at offset 4096. Steady-state wins are only against widening.

**Limits**
- Lean `select` offsets fit only the scalar-tail listing; its "tail" run is labelled exploratory and loses 1.26–1.50 at 480/1024, though both listings share that loop word for word.
- Stereo sizes differ from the pre-stated 128/257, with no placements. Tile sizes 1 and 256, leaf timings, `safe` and TRN controls are unreported.
- Rust arms use `unsafe`; guarantees differ.

**Beating Rust:** steady state ties, so win at edges with a checked overlapped final vector replacing scalar tails.

**Next step:** memory-operand lane maps (LDn/STn), decoded independently like `perm`.

Not ratified.
