# LLP 0049.012.005, Fixed views — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcode126.txt, SHA-256 2e1a897bc651208617b1c3619671a0d225ed5bf3a8095904ab558c5b6bf6f1c7

**Findings**

1. **Medium — `fixed.lean.in` rejects valid specializations.** The `change` step requires definitional equality between the zero-fuel and arbitrary-fuel fallback values before using the length premise. Try a caller that returns the selected operation when `xs.length == 4` and executes a modeled loop otherwise. At width four, every fuel succeeds identically, but reduction on symbolic `xs` can remain stuck. Eliminate impossible shapes and simplify guards before requiring fuel independence. This is a completeness problem, not an unsound proof.

2. **Medium — `View::check` unnecessarily couples unrelated modules.** Add a private `fixed_4_cleared` helper to an unrelated, separately compiled module, then request `read.cleared=4`. The graph-wide name scan rejects it even when the private helper has no linkage conflict. Check translation-unit identifiers locally and externally visible symbols globally.

3. **Low — `graph.rs` obscures independent proof failures.** Request a valid fixed view alongside a deliberately false model equality. Any replay failure receives the fixed-view diagnostic. Preserve the underlying obligation and distinguish combined replay failures from failed totality proofs.

**Soundness evidence**

The universal theorem includes zero fuel and fixes one result. Lean replay checks reported axioms, and the adapter retains fail-stop semantics. I see no demonstrated false acceptance. The continuation theorem preserves an identical pure consumer. Negating one implementation’s branch condition remains an essential negative test.

**Rust controls and performance**

The supplied Arm64 object eliminates length and status checks and implements a balanced reduction. It establishes neither linked behavior nor performance parity. The packet lacks linked disassemblies, paired timings, memory measurements and Rust assembly.

Require equivalent field borrowing, target features, optimization settings and separate compilation for the borrowed Rust control. Preserve optimized inline Rust and unchanged shipping Rust as independent baselines. Check whether Rust eliminates materialization or folds the predicate directly into a branch.

K’s strongest opportunity is specializing the four consuming branches, allowing direct branching on the reduction and eliminating the scalar call boundary. Prove each consumer’s decision and compare against equally fused optimized Rust.
