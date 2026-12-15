# LLP 0038, Borrowed script cells — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-CellLoans.rTuQET/panel/cellloans.txt, SHA-256 a833ac600cab4eb750a912a10253d9a02102621422dc72717d3074d74b8de5e9

**Revise LLP 0038. Keep the direct-output experiment and shipping Rust.** The pilot justifies continued investigation. Adoption and a general language feature should wait.

### Correctness and ownership

The scalar convention is consistent. Rust stores the second word little-endian and decodes it before extracting the tag or scalar. Both K paths mask the low 21 bits. Surrogates and values above U+10FFFF fail. Add tests using actual constructed Cells across all nine tags, including supplementary scalars, and generate the stride, offset and mask from one definition.

The prefix protocol appears sound. Only the first closure can cross `base`. Subsequent closures settle local bytes exclusively before the triggering cell. Inheritance correctly distinguishes published history, the newly closed prefix and settled local output. An opener still in the pending run cannot override the closer. The closer retains its own commitment bit.

Rust applies the prefix before retrying growth, page restoration or history lookup. Missing history leaves the matching frame intact. Extra pops consume credit without advancing the cell. Disjoint borrows end before suspension, and cancellation drops task-owned storage. However, an arbitrarily long prefix or final suffix still fills without another checkpoint. Measure worst-case poll latency and resolve shipping poll differences.

Preserve observable failure order. Test an eight-cell speculative ASCII probe containing an earlier growth request and a later invalid scalar. Growth must win. Test late failure following both prefix closure and local writes. `SCR_BAD` requires discarding every edit.

### Borrowing and language design

`IntoBytes` on public `Cell` exposes its representation to callers despite private fields. The derive also carries substantial compilation cost. Prototype a generated Rust backend specializing the borrowed loop over `&[Cell]` through an inlinable scalar accessor. Alternatively, evaluate private `[u32; 2]` backing storage with safe slice flattening, explicitly accounting for the public `Flow.cells` API change. Neither requires host unsafe code.

Keep explicit `edit`, loop bounds and credit control. Investigate checked strided reads, range fills and reusable arithmetic refinements through separate sub-RFCs. Repeated guards and proof-driven helper extraction impede authoring. Lean’s 817 approved sites establish limited safety properties. Layout, publication invariants, generated code and equivalence remain separate obligations.

### Performance and compilation

K trails fused Rust by 32% on brackets and 43% on editor selection, while winning 42% on long ASCII. Profile failed ASCII rescans, boundary calls, repeated validation and fill lowering. Give fused Rust the same bulk ASCII opportunity. Fix Aligned’s unchecked `heads[top-1]` for corrupt frames with three heads.

The 4.52-second clean-build penalty measures four noisy host pairs with native artifacts prebuilt. Repeat isolated clean and incremental builds against tuned Rust, including generation, verification and linking. Measure authoring time separately. Report launch-group uncertainty, stack and static costs alongside heap. Require affirmative parity evidence per primary workload before adoption.
