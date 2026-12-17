# LLP 0047.010.001, Read origin — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observations103.txt, SHA-256 1d6660bf994bdc3a04f79f46d3c4806677907adcad36cbfafb428510a6208923

**Disposition: not ratified; trial-worthy only.** I found no false acceptance of the trace theorem on this listing, but the packet shows no evidence it was checked.

**Counterexamples (all pass the seven claims)**
- **Wrong view, word 126 or 131** (`x4`→`x5`): loads 127/132 are unclaimed and the lengths are equal. Eight of twelve loads carry no claim (23–25, 50–52, 127, 132). Report unclaimed memory words.
- **Lane swap at `limits`** (`ldp w14, w13`): the handler walks another row's edges in bounds. This is Astra's defect one load upstream. `x13@limits.0` cannot express it, because `add x13, x13, #2` breaks the unbroken definition; it needs a loop-carried origin form.
- **78→45 and 120→87**: rejection rests on existing bounds and work checks. Keep both as no-authority controls.

**Evidence gaps**
- 5,217 = 37×141 is the rejected late image; this one has 38 branches. Nothing transfers.
- The JSON says `proved:false` and records no claims or verification cost. `Checked` has no path conjunct and `certified` is truncated.
- `forward.py` has no stores, so only the address fact is exercised there.

**Rust**
- K wins only against matched dense and original Rust. It loses to tuned capped (1.32 prepared, 1.04 full) and specialized (1.12–1.14).
- Tuned Rust is about 0.75× original, a larger gain than K's with no new trusted base; no arm is labeled shipping.
- Shared machine, descriptive intervals, guard parity unstated.

**How K could win with the same guarantees**
- Replace the per-call sweep (19–37) with a caller-proved zero fact.
- Validate edges once instead of every pass. That needs disjoint stores to stop invalidating read-only `graph`/`edges` snapshots, plus content facts safe Rust cannot carry.
- Make lane insertion (101–114) branch-free; no memory effect, so claims stand.
