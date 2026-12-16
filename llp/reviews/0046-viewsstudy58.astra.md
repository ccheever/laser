# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewsstudy58.txt, SHA-256 2480f4b99f0980fc34a41811c7c9cb84f73a09897f4c0879fa7692371af344e7

**Design**

Allow 1–6 independently typed parameters and 1–8 named u64 results. Give each view a base, element width, prefix size and coverage mask. Index symbolic words by parameter and byte offset, with a separate scalar namespace. Require ordered portable reads per view and exact machine coverage per view. Decode unshifted scalar BIC as `a & ~b`.

Guard every prefix in elements before any load or output write. Preserve bounds status and untouched outputs on failure. Invalidate only the overwritten base, including through a W alias. Permit last-load reuse. Quantify over independent contents to cover immutable overlap. Verify guard lowering, argument placement, clobbers and result extraction separately from arithmetic equivalence.

**Register experiment**

Place four bases in x8–x11, `after` in x0–x3 and `live_in` in x4–x7. Process two words together. Load normal directly into `after`, reuse x12–x13 for definitions then exceptions, and load uses into `live_in`. Inspect final assembly for spills, moves and forced materialization of successor unions.

The strongest opportunity is keeping those unions in registers across an inline boundary. Compare four borrowed views, a scalar lane helper, and a specialized no-exception path selected during successor processing. Give Rust identical specialization opportunities. Preserve reverse updates and both change tests.

**Evidence**

Challenge optimized Rust with inline scalar and explicit NEON BIC variants. Inspect whether LLVM already vectorizes or eliminates temporaries. Matched indirect calls can conceal shipping Rust’s inlining advantage. Pair whole-pass and emitter timings against untouched Cargo and unchanged rebuilds, reporting uncertainty, peak memory, stack traffic and operand frequencies.

Check every live set, convergence and generated C. Exercise independently short and overlapping views, swapped bases, missing guards, self-edges, exceptional clobbers and register 255.

Measure cold and incremental compilation, proof time and peak RSS, certificate and cache bytes, object size and linked text growth. Track specialization duplication. Arithmetic proof leaves write-back and binary correctness open.
