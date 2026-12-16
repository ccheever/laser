# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/viewscode58.txt, SHA-256 e1d581cf57596e0405e27bff4245eb03684a96a342a3baa4346ec3be716380a2

## Demonstrable findings

- **Guard dominance remains unverified.** `machine.rs::render` calls the portable reference before emitting the new guards in comparison mode. Earlier valid views can therefore be read before a later short view fails. The C test searches the entire preceding text for guard strings, which cannot establish dominance. Check each generated function’s control flow separately and exercise a deliberately dropped guard.
- **The maximum-width ABI test is insensitive to input substitution.** `wide` returns only the sixth view, and all six pointers reference identical data. A bridge supplying the wrong valid pointer could pass. Give each view distinct contents, retain a separate aliasing case, and initialize failure outputs with nonzero sentinels.
- **The negative proof tests accept unrelated Lean failures.** `swapped_bases_and_wrong_last_lane_do_not_prove` accepts almost any non-timeout error. Require successful decoding and concrete disagreement for operand reversal and swapped bases, as already done for the last lane.
- **Proof extraction introduces potentially quadratic work.** Lean’s `portable` replaces indexed arrays with reversed lists. Repeated references to early nodes require increasingly long traversals. Measure proof time and peak memory on existing builds and adversarial 256-node computations.
- **Benchmark comparisons lack direct optimized pairs.** Every integrated alternative is paired against the common control or shipping build. Pair borrowed K directly with `rustborrow` and compare against `rustsimd` under identical successor handling. The isolated liveness baseline is rebuilt control, while analysis and emission use shipping Rust. Report these distinctions explicitly.

## Semantics and remaining uncertainty

The per-parameter coverage masks, scalar-inclusive symbolic offsets, base invalidation, early-clobber constraints and saved outputs appear consistent. Independent symbolic inputs conservatively cover immutable overlap. BIC operand order, preserved flags, D-lane encodings and recursive byte projection agree with the supplied model. Lean equivalence remains conditional on successful guards and correct bridge execution.

Add a direct self-loop regression and an eight-output case with overwritten input registers. Neither is established by the supplied transfer workload.

## Performance

The linked vector bridge occupies 156 bytes versus Rust’s 104, with eight lane extractions and four paired stores versus two Rust stores. Try pinning vector inputs to incoming pointer registers `x0,x2,x4,x6`, retaining tied constraints and completing loads before extraction. Benchmark the existing half-result and borrowed variants against equally optimized Rust.

Report paired uncertainty by process and link order, stack traffic, copies and heap costs separately. The allocator instrument observes Rust allocations only. Timings remain pending, so neither parity nor superiority is established.
