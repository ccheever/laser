# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienstudy65.txt, SHA-256 c79241b6f928a28cd001b28e471d526e50f8cdbf4a45a1985b76a0ea632cd455

**Challenge to Alien conclusions:** Based on the author’s summary (not independently verified), the lead recommendation—Alien-style dual-entry workers—targets the wrong bottleneck. The packet’s own Ibex3 data shows the split indexed solver is 17–20% slower than Rust *and* slower than unsplit K, with 2,080 vs. 1,212 bytes, 41 vs. 24 frame refs, 99 vs. 48 branches, and per-call vector-lane marshaling. Optimizing a boundary that shouldn’t exist over-imports Alien’s architecture. Likewise, Alien’s post-RA checks sit outside its Lean proof and share compiler machinery; treat them as bug-finders, not soundness proofs.

**Rust comparisons & beating Rust:** Comparing K against “shipping” vs. “optimized” Rust is confounded unless Rust faces identical safe-code guarantees, target flags, and call boundaries (no `unsafe`, matched target dispatch). K can beat safe Rust with the same guarantees by combining **loan-bound quantified evidence** (proving once that every row’s successors and handler intervals are valid 4-word offsets) with **region fusion**—eliminating both bounds checks and call-boundary marshaling that safe Rust cannot elide without `unsafe`.

**Strongest incremental move:** Defer dual-entry cloning. First run **scan+pass fusion** (Table row 4) with **assumption-checking replay** (Section 3) on swapped-column and straddling-write negatives, plus independent post-allocation lane/flag checks.

**Why it could be unsound or slower:** Fusion and quantified proofs can be **slower** via spills, code bloat, and solver cost (proved builds already rise from 0.26s/84 MB to 1.71s/771 MB), and **unsound** if straddling writes or offset subslices escape invalidation at joins.
