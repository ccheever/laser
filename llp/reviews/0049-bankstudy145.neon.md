# LLP 0049.016.006, Upper vector registers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bankstudy145.txt, SHA-256 3ccabceb782e1f30f1064299c8303d038292c558887debb17f5cb3b2f60cad0f

**Assessment:** The methodology is disciplined: paired ratios, link-order/placement resampling, and the duplicate-route control (catching 1.072 noise at 46 words) prevent overclaiming. The 7.6–15.6% inline-edge gain holds at 32–46 words and vanishes at scale; 8/4/2 cleanup shows diminishing returns (+408B/export, regression at 32 words). The V16–31 diagnosis is right: `step`'s blanket `d<16` guard protects X-writes from vector-to-scalar moves, so widening needs per-bank checks.

**General Design:** Replace hardcoded limits (8/16/32) with one AAPCS64 volatile-bank predicate (`x<16`; `v<8` or `16≤v<32`) across syntax, `bind`, proof writer (`vWrites` is already `u32`), and Lean. Move guards into `File.put` and `File.putV`, drop `step`'s blanket `d<16`, and map `Lane(v,i)` to `16+2v+i` (`<80`). Keep `bind` width-agnostic.

**Discriminating Trial:** Run a 2×2 on M5 Ultra across two kernels (lane add-xor and a higher-latency/partial-result op like horizontal reduce or widening multiply-add): (4 vs 8 live vectors via V16–31) × (ordinary K indexing vs block `ldp`/`stp` views with advancing slices). Test 32–64 and 256–4096 words to separate register pressure from address/branch overhead.

**Rust Challenge:** `edges.rs` uses `target-cpu=native`, `unsafe` raw pointers, and LLVM-scheduled intrinsics (with a 4-word tail, not 8/4/2), whereas K uses standard release flags and C-level `__asm__` register pins. This conflates LLVM scheduling and flag differences with verification cost.

**Faster K (Same Guarantees):** Hoist vector constants out of loops; emit `__restrict__` where `edit` proves disjointness; widen `pairStep`/`arity` for multi-vector `ldp`/`stp` blocks; use advancing slice cursors to eliminate tail address recomputation.

**Stop Conditions & Composability:** Stop if 8-vector K stays within the ~7% placement noise floor vs `hand.s`, regresses small sizes, or spikes proof latency. Composing V16–31-bound blocks inside callers (`frame.in`) shrinks scratch registers, causing spills or cross-helper collisions unless `bind` remaps per call site.
