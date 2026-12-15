# LLP 0041, Research and three proposals, first review — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review of the port research, examples and measurements. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/language142.txt, SHA-256 287866925ce3e7fafe083f7b1fc03baa802a566fbdcacbcaace83f407c0d176a

# Independent review of LLP 0041

**Overall verdict — Revise.** The integer evaluator is a demonstrated correctness defect and deserves priority. The other proposals address plausible inconveniences, but the packet establishes neither their frequency nor their cost across Exact3. The inventory measures source shape, and the game examples measure repetition. Neither measures developer throughput.

The strongest missing prerequisite is **a reusable differential test harness for port boundaries**. Before parallel work, give each team an executable reference adapter, deterministic failure injection, and trace comparisons covering published data, untouched storage, drops, credits, retries, cancellation and traps. Flex’s unresolved trap accounting is a concrete reason. A shared harness could prevent more expensive mistakes than either ergonomics proposal.

## 0041.000 — Constant checks

**Verdict — Prioritize, revise before implementation.**

- Specify `usize` semantics explicitly. The evaluator currently treats it as 64-bit. Establish whether this is a language guarantee or target-dependent, then test 32-bit Wasm and 64-bit native builds accordingly.
- Resolve shift operand typing. Ordinary lowering exempts shifts from equal-width checks. Specify negative counts, differently typed named counts, truncating left shifts and signed operands. Test counts at width−1, width, width+1 and large values.
- Define byte versus integer interoperability, Boolean short-circuit behavior and the treatment of unused invalid declarations. Test imported aliases and malformed expressions independently of their eventual use.
- Use an independent arbitrary-precision oracle for checked and wrapping arithmetic. Exercise maximum unsigned products, signed minima, remainder overflow and nested cancellation. Compare folded values against dynamic Pilot and generated C, including optimized builds.

The current probes establish acceptance, not returned values. `certify_ok` can remain true even when `ok` is false. Assert both diagnostic outcomes and executable results. Replace the blanket hash-preservation criterion with preservation for semantically unchanged constants. Corrected shifts must invalidate affected artifacts, including previously cached compilations.

## 0041.001 — Floating constants

**Verdict — Defer pending stronger demand and a rounding specification.**

The geometry sample repeatedly names zero and one. Count genuinely shared domain coefficients and compare against contextual literals or typed locals in representative edits.

Binary64-first conversion can disagree with directly rounded binary32. Include `1.0000000596046448`, which rounds differently under those paths. Specify compatibility with existing K locals and document any divergence from equivalent Rust literals. Test underflow to signed zero, subnormals, maximum boundaries, negated aliases and emitted C round trips by exact bits across targets.

Require positive and negative contract tests, Beam coverage, public/private hash separation and dependent rebuilds after sign-only changes. Withdraw if meaningful duplication is scarce or proof lowering cannot preserve semantics. Measure generated instructions and storage against locals.

## 0041.002 — Sibling diagnostics

**Verdict — Revise and trial.**

Derive a sanitized rejection reason only after establishing K-public visibility. Report parameter position or result category without nominal names, fields or private signature details. Include projected parameters and deterministic precedence for multiple failures.

Test indistinguishable missing/private/ABI-only diagnostics across text and JSON, including secondary `LSR0202` and unresolved-use errors. Exercise graphs of at least eight modules to activate parallel processing. Test warm caches and public-to-private edits with unchanged restricted interfaces. Ephemeral reasons must never become stale or disclose formerly public information.

Compare against a cheaper generic hint. Keep detailed diagnostics only if they improve first-attempt repairs without measurable build regression.

## Performance and progression

None of these RFCs demonstrates a native speed advantage. Benchmark matched algorithms, layouts, batching, optimization settings and call boundaries against optimized Rust and shipping Rust separately. Record paired uncertainty, integrated tails, stack, allocation, code size and incremental build costs. Investigate small-budget overhead and unnecessary boundary crossings first.

Continue experimental sections after correctness, ownership and baseline measurements. Preserve Rust wherever parity remains unresolved. No adoption or ratification is warranted by this packet.
