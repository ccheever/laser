# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/walkstudy60.txt, SHA-256 58510c97e899e046c849701a94479d9a3e48d9900c4a3f0fc8b29709a0a91eaa

**Top Three Fundamental Issues & Remedies**

1. **Per-iteration guard and materialization tax—not output count.**
   A 5-view inline block pays five bounds checks per instruction plus 64–80B record materialization. Extending named outputs to 10 D-lanes bloats the bridge, Lean proofs, and Clang spills; half-blocks double guards and split scheduling across opaque barriers.
   *Remedy:* Reject both 10 outputs and half-blocks. Add `eor.16b` and reuse existing `umaxv`+`umov` to collapse the 256-bit diff (including bit 255) into one scalar flag. Either keep a 3-view, 8-lane block (letting Clang diff), or allow `stores` plus one scalar `output`—paired with entry-hoisted fixed-extent views so bounds checks run once per pass, not per instruction.

2. **Confounded Rust baselines and unexploited branchless wins.**
   Shipping Rust pays `Vec<Vec<_>>` pointer chasing, per-edge bounds checks, and two ~45%-mispredicted `if !=` branches per transfer. Plain flat Rust still pays inner-loop bounds checks and branches.
   *Remedy:* Add an *optimized* flat, branchless Rust baseline so K does not claim layout or algorithmic wins as codegen wins. To beat *both* Rust baselines with identical safety guarantees: validate all graph indices `< n` once at entry (preserving malformed-graph safety without inner-loop checks), store `after`/`live_in` unconditionally (lines are already hot from loading old sets), and OR diffs into one loop-carried register checked once per pass. Pack `(defs, uses)` and `(live_after, live_in)` AoS to cut base-register pressure, and consider a `num_regs <= 128` fast path (the census shows >99% of transfers never touch upper bits).

3. **Verification gaps and build/disk overhead.**
   Local word proofs exclude guard dominance, view/writable-slice aliasing (notably self-edges), and fixpoint termination. Meanwhile, comparison-mode blocks (356–408B, 80B frames) threaten I-cache, compile time, and disk.
   *Remedy:* Keep Lean proofs local to arithmetic, enforce read-before-write disjointness on self-edges, charge CSR conversion to the integrated benchmark, and log branch misses, binary size, Clang time, and disk alongside wall time.

**Favored Path & Worthwhile Compiler Changes**
Benchmark ordinary K on flat CSR first with entry-validated indices and branchless pass-level `changed`. Implement only `eor.16b` and loop-hoistable fixed-extent views (keeping the 8-output cap). Add `stores` plus one scalar `output` only if profiling proves Clang spills the 64B result or fails to vectorize the diff; defer new branch syntax or calling conventions.
