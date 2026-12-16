# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joindraft65.txt, SHA-256 fe0065e4af6810fa32c4b4ddc13822499eab6863f351724fb881177f5edee7a4

**Must fix before testing**

- **Eligibility.** The listing assumes the carried state is the fallthrough successor. Prove that every admitted row has either `(a=i+4, b=NONE)` or `(a=jump, b=i+4)`, with no handlers. Specify the seed at every run boundary. A jump-only row currently skips the indexed read and consumes an unrelated carry.
- **Aliasing.** Bind `x6` to the full allocation underlying the selected column, including its origin relative to the reverse cursor. Require four-word-aligned run boundaries or prove overlapping row reads explicitly. Otherwise an indexed row can straddle updated and untouched words. Preserve exclusivity against every other writable column and the descriptor.
- **Widths.** Specify how `w7` represents capacity. Truncating a large row count can reject valid reads. Saturating at \(2^{30}\) suffices for a shifted u32 offset. Prove address arithmetic and descriptor predecrement separately.
- **Exact control.** Decode both forward displacements, condition codes, flag dependencies and address scaling. Prove skipped paths perform no indexed access and preserve the carry. Mutate the bridge’s base independently of its capacity. Arbitrary extra words establish transfer equivalence only after connecting them to live memory.

**Small generalization**

Allow compile-time selection of either descriptor field as offset, with the other as marker. This accommodates reversed successor ordering without another runtime branch or a general control-flow language.

**Performance challenge**

Six consecutive conditionals establish possibility. Measure eligible run-length distributions weighted by executed passes, scan costs and boundary frequency. Include an ablation against .042 splitting with identical caller checks.

Give optimized Rust the same run discovery, carry, validation amortization, target features and inlining opportunities. Rust calling identical assembly isolates bridge costs. Shipping Rust establishes adoption value independently.

K could win by scheduling independent kill/use loads across indexed-load latency and retaining carry and change accumulators across longer runs. Test that schedule against equally tuned Rust with paired integrated timings, memory costs and exact pass snapshots. Keep Rust while parity remains unresolved.
