# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/writercode88.txt, SHA-256 a256649eb628b1f28a9fdc7c18046101690ab75b08650e63ebe21d457425fef7

## Findings

1. **High — The shared-producer Rust comparison is unestablished.** `include_trial` copies selected portions of `writer_pairs.rs`, excluding `through_writer` and potentially the Rust benchmark wrappers. `use super::*` makes the original implementations available. Consequently, `written_rust(&fs)` and `writer_rust(f)` may still use the previous writer, which lacks the new lane checks. The packet omits their definitions. Define the Rust integrated arm explicitly inside `authored`, using its local `write_graph::<false>`, and verify identical allocation counts and capacities.

2. **High — Finished-call timing uses different storage.** `rows_rust` consumes `graphs`, while K consumes independently allocated `data`. The identical-K noise control cannot detect systematic differences in alignment, cache residency or allocation placement between those collections. Give both consumers the same finished allocations through a borrowed Rust solver interface. Match scratch clearing, result consumption and pass limits.

3. **Medium — Replay incompletely checks input preservation.** `replay()` compares graph and edge storage only after both calls and never compares `d` or `u` afterward. A faulty first call could affect the second. Snapshot all four immutable inputs and verify them independently after each invocation. Run both invocation orders with fresh fixtures.

4. **Medium — The proposed binding omits benchmark code.** The identity includes generated writer bindings, C fragments, assembly and flags, but precedes generation of `producer.rs` and incorporation of `authored_pairs.rs`. Changes to producer scheduling or timing wrappers can therefore retain the same identity. Record a separate final experiment digest covering those sources and build settings.

## Rust comparisons and optimization

The scan comparison isolates removal of validation **given the strengthened producer**. It cannot establish the net benefit of moving validation into construction. Measure the previous producer plus rescan against the strengthened producer plus direct entry, alongside the existing paired controls.

Retain independently optimized safe Rust with its preferred allocation schedule. Label `live_original` as rebuilt original-source Rust. Shipping-binary performance remains unmeasured. Report paired uncertainty by link order, allocation counts, peak live bytes and retained capacity.

To beat Rust, profile the per-function entry overhead and handler-free workload share. Try generating a specialized empty-handler loop selected once from the finished view, preserving sentinel handling, scratch bounds, pass caps and machine admission. Investigate eliminating repeated overlap checks through verified propagation of the typed borrow and exact argument mapping. Measure both optimizations independently against equally specialized Rust.
