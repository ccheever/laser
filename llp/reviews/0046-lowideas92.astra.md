# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lowideas92.txt, SHA-256 59609b3c73cd3804e0539ff8a68b1e69abea2e200ce970262f6dfabe4ac8c7a0

## Ranked proposals

1. **Make failure effects checkable.** Add `reject invalid before_edit`. Propagate a may-have-stored bit through the control-flow graph. Reject any feasible edge reaching `invalid` with that bit set. Exhaustion may retain edits. Today the handler branches to `invalid` after earlier rows can commit. `valid` implies those branches are unreachable, but the listing alone does not establish that. Prove the even, bounded edge interval and aligned target from immutable validator evidence. Until then retain the guards and distinguish an internal trap requiring scratch disposal from ordinary rejection. Mutate each premise independently.

2. **Let authors assert register lifetimes.** Start with `dead x6, x8 at handler` checked against existing live sets, including aliases. Trial parking limit and pass count in `v0.d[0..1]` after incrementing the pass count, restoring both on row-loop exit. Use the freed registers for the handler pair, keeping accumulated bits and diff in general registers. This removes lane transfers per edge at a cost per pass. Reject missing restores on any exit. Compare decoded words, results and cycles across empty, sparse and handler-heavy graphs. Register pressure alone predicts no win.

3. **Name index units independently of access width.** Allow `rows values = data.words / 2` and `index w4 in data.words`. Treat the latter as a proof obligation on the reaching definition, never an assertion granting bounds. Derive the four-byte scale independently from the eight-byte footprint. Reject a row ordinal substituted for a word offset, even when numerically in bounds. Test both gather and packed scales, sentinel paths and last-row accesses. Keep explicit instructions.

4. **Share validation evidence before sharing a writer.** Generate a typed method table keyed by resolved method identity, with separate argument maps, edit loans, extent checks and linked sites. Share only immutable construction facts. Identical field policy is a reasonable initial restriction but insufficient to establish correct substitution. Swap equal-length `defs` and `uses`, then swap linked sites. Both must fail independently. Require a second unrelated consumer before generalizing.

## Comparison corrections

Gather’s machine rejection returns zero, while public rejection returns all ones. Both are possible digests. Test rejection through a separate status observation.

Compact K already loses to matched and independently specialized Rust. The original rebuild establishes no shipping advantage. Give safe Rust identical validated construction, compact reads and fallback opportunities. Charge failed speculation, measure actual read amplification, and compare integrated emission against separately identified shipping Rust. Report placement-specific uncertainty and peak memory. Keep Rust wherever parity remains unresolved.
