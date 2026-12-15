# LLP 0035 incremental line hashing — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line hash port and bounded addition proposal, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Glyph.hEDwQp/panel/glyph.txt, SHA-256 bbe918ad201d94b496f5bc5b666a11c3c031cd757a709c3f11c3d365e7cdc2b5

**Disposition — Keep shipping Rust. Continue the experiment. Conditionally support .003.**

1. **Correctness and ownership — strengthen the independent oracle.** The cursor arithmetic, publication order, length prefixes and bitwise float treatment look correct under the stated caller guarantees. Projected values preserve Rust ownership. Lean replay leaves the host projection and hash schema unverified. The fixture gives every glyph and text range the line origin, and every atomic the same source range as the line’s bytes. Substituting those fields could therefore survive differential testing. Generate independently varying positions and ranges, then deliberately mutate each projection to establish test sensitivity. Also document the assumption that `DefaultHasher::finish()` exposes resumable internal state. Inspect whether generated bindings initialize output storage before passing it to wire’s `&mut` parameters. Uninitialized storage would invalidate that Rust control.

2. **Performance — investigate the serial hash dependency alongside batching.** K beats shipping by roughly 10% on short and long, but loses to optimized Rust by 15.48%, 13.18% and 5.80% across standalone workloads. Rich also regresses against shipping. Every primary layout comparison remains inconclusive. Wire is a useful control, yet the long K/wire regression of 12.98% [2.71, 21.27] challenges a boundary-only explanation. Test four projected glyphs per checked call with scalar tails, preserving budget boundaries. Independently specialize narrow glyph IDs and clusters by collapsing their trailing zero bytes into wrapping prime powers. This shortens the dependent multiply chain. Give inlineable and separate-object Rust both optimizations. Measure projection, stack, spills and actual 5–13-glyph runs. Reject either hypothesis if paired measurements exclude improvement on its intended workloads, or correctness or ownership changes. Uncertain gains remain experimental.

3. **Verifier and ergonomics — approve a bounded prototype.** The three inequalities sum directly to the desired bound with unit multipliers. Search both summand orientations, index endpoint bounds outside the truncated relevant set, cap candidate work and require checked certificate replay against original hypotheses. Require a genuinely independent second example, negative cases and compile-time measurements before merging. Natural checked addition materially improves readability over the unreachable guard. Defer broader search, join propagation, hash intrinsics, new syntax and ABI changes. Attribute no runtime benefit until generated code demonstrates one.
