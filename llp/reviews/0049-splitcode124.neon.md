# LLP 0049.012.003, Separate providers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/splitcode124.txt, SHA-256 39ef2501c63b2cd930e28255ddb788c165e0808680e314f3c709c5978a230664

### Correctness Findings

1. **Lost `--require-model-eq` obligations (`prove_asm.rs:148`, `owner_cmd.rs:31`)**: [observed] `Settings.model_eq` is `Option<&str>`, and `owner_cmd.rs` allows repeated `--require-model-eq` flags. [inferred] `value("--require-model-eq")` retains only one occurrence, silently dropping additional equivalence pairs while publishing a passing receipt. *Regression*: `--require-model-eq a.f=a.g --require-model-eq a.bad=a.g` can publish without checking `a.bad=a.g`. Reject duplicate flags or collect all pairs.
2. **Global solver limits & masked errors (`caller.rs:321`, `graph.rs:172-175`)**: [observed] `bounded_replay` enforces one global 45 s timeout and 65,536-byte report cap across all providers, entries, and comparisons, contradicting `graph.rs`'s "per comparison" wording. Any Lean replay failure (even a broken `--emit-caller` equation) is relabeled "inconclusive" when `--require-model-eq` is set. *Regression*: four valid comparisons taking 12 s each time out globally.
3. **Duplicate root identities & flag parsing (`caller.rs:257-279`, `main.rs:91-93`)**: [observed] `signatures.insert(name, ...)` overwrites earlier root indices if `--emit-caller` repeats a name (e.g., `entry.pair,entry.by_batch,entry.pair`), proving `entry2 = entry1` while leaving `entry0` unchecked. Also `main.rs` mixes `starts_with("--require-model-eq")` with exact `s == "--emit-caller"`, rejecting `--emit-caller=...`.
4. **Imported product scope (`forward.rs:102`)**: [observed] `src.defining_mod.is_none()` soundly blocks cross-module record aliasing, but rejects transitively re-exported `Copy` `u64` products (e.g., `types.Lanes4` returned by `reduce.update`).

### Rust Comparison Challenge & Path to Beat Rust

[observed] `by_batch` and `by_record` match `paired` (0.996–1.004) and beat `ship` (0.422–0.830), but `ship` reflects an unvectorized/unbatched baseline, not a language ceiling: tuned baselines (`pair30`, `four`, `split`) reach parity on `fresh` (~1.00), and `split` beats K by 0.9–1.8% on `vectors` (1.009–1.018). Moreover, `fresh` (~260–315 µs) is dominated by non-kernel overhead, and linked disassembly, spill counts, and Rust build flags are omitted.

[hypothesis] K can beat tuned Rust with the same Lean guarantees by: (1) using proved caller preconditions (`data.len % 4 == 0`, 120-word prefix bounds) to elide inner `tail`/`take` slice checks; (2) proving a wider Harley-Seal/CSA NEON block to halve `uaddlv` widening frequency; and (3) keeping `Lanes4` live in `v0`–`v1` without call/spill overhead on short `vectors`.
