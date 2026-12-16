# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/alienideas66.txt, SHA-256 6292068abf8596a092083aceb1cc702002e6edb4894274318335393d0ad40642

**Independent view, not ratification: the sub-RFC should target the boundary, not the guard.**

From the packet, the 27-word region runs about 285k instructions (14,287×18 + 1,040×25 + 2×1,095). The capacity test is 2,080 of those, or 0.7%, which sits inside the `*_noise` band, and `b.hs` was never taken. Timing cannot resolve the 2×2's guard axis. Meanwhile 1,095 entries each bind eight integer and four vector locations, and boundary cost is exactly what the new query does not report.

## Ranked directions

1. **Edge cost ledger (report only).** For each direct edge into a region, list the caller-side checks, moves, lane packing and spills, weighted by replay counts.
   - Falsifier: if the ledger explains under half the gap, the entry theory is rejected.
2. **Loan-scoped shape conjunction.** `initial` already compares three lengths once per solve (113 times). Bind that one relational fact to view identity and generation, and let it discharge cursor obligations at entry, leaving `lo ≤ hi`. Extent survives content writes and re-lending kills it.
   - Falsifier: per-entry checks must fall to a stated count with zero diffs on existing cases. A same-length, identical-content wrong column, a stale view and a nonzero origin must all be rejected.
3. **Fuse by authorship, not cloning.** Put run discovery and the row loop in one enclosing region, with accumulators staying in place.
   - Falsifier: it lands within noise of no-boundary K, or the inner region is withdrawn.
4. **Guard discharge.** Proof and diagnostics only, with no timing claim.

Defer second entries and stored plans; 96 of 113 graphs reuse a plan once.

## First experiment

Run a dose–response with no compiler change. Hold rows fixed and split each run into 1, 2 and 4 calls; the accumulators pass through, so results stay identical. Fit time = a + b·calls for K and for Rust.

- **Prediction:** b_K × 1,095 is roughly the 17–20% gap, and b_Rust is near zero.
- **Ledger check:** direction 1 must account for b in counted instructions.
- **Interventions:** directions 2 and 3 must each cut b by their ledger-predicted amount.
- **Kill criterion:** if b explains under a third of the gap, stop entry work.

## Challenging the comparison

- **Trusted control:** "Rust calling the same instructions" is unchecked assembly. Rust verifies nothing about cursors, W/X widths or flags, so label it trusted.
- **What "beating Rust" means:** K matches the trusted arm while proving what Rust trusts. K is faster than safe Rust only when Rust gets the same representation, target features, run discovery and fusion.
- **Noise:** `rows_join` swings from 0.92 to 1.03 across cells, so layout effects rival the gap. Make dynamic instruction counts primary and time confirmatory.
- **Labels:** row labels are undefined in my packet, so I could not tie the 17–20% to a row.
- **Holdout:** choose the second routine after the freeze, since both announced examples are known.

## Simpler path

Ordinary K with no run boundary already beats the bounded solver. Make that the null hypothesis: a machine region ships only if it beats it.
