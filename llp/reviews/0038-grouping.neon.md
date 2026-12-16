# LLP 0038, Constructing directional runs — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-Runs.wb963i/panel/grouping.txt, SHA-256 3f155a6f7501f9dc69c3db4b3e01d663d09c7b4fd68a130d7e7199dd614c9cb0

**Disposition: Revise.** Keep this stage as an LLP 0038 experiment, but do not adopt it: it fails per-workload parity against shipping Rust and trails equivalent Rust codegen.

**Correctness, scheduling, ownership, and guards.** The run and edge logic holds across valid upstream states, including `n == u32::MAX`. Because `active` is strictly increasing and `PDI` is never X9-removed, any matched `PDI` after a run’s final isolate opener (`link > last + 1`) must lie in a later run (`id > run`), even under depth overflow or embedded `B`. Distinguishing roots (`run < at`) from continuations (`run >= at`) is sound because `at` freezes during jumps and every jump moves strictly forward. Credit accounting matches `shipping.rs` (1 per original scalar, active scalar, root attempt, and visit; 1/256 for fills and copies), and `due_chunk` stays within each poll’s room. Ownership is clean: `words` drops before `sequence::apply` (cutting peak heap), and zeroed error returns (`run_bad`/`order_bad`) reliably trigger host assertions that unwind private state. Two caveats: retaining both `Packed` and `Wide` paths in `resolve_steps` inflates the future to 2,048 bytes (nearly 2× shipping Rust’s 1,056), and `ends.resize(end, 0)` zero-fills up to `active.len()` even when only one run exists.

**Syntax and ergonomics.** The K code is compact and warrants no surface-syntax changes. The main friction is Lean’s linear CheckIr rejecting `1 + (prev & 1)` and `paid += 1` (forcing explicit branches and `tick + 1`), plus undocumented magic bitmasks/flags (`>> 16`, `| 4`, `& 24`) manually coordinated across four files instead of shared constants.

**Benchmark critique.** The 18–62% `section` speedup over `ship` comes from the packed layout (4 vs. 5 allocations, reusing `PDI` high halves), not K. End-to-end, K fails per-workload parity against `ship` on `public` (6/12 slower, up to +37.2% on `overrides`), `scheduled` (3/12 slower, up to +25.8%), and `prepare` (3/12 slower, up to +10.0%). Against identical-algorithm Rust (`aligned`/`abi`), K wins 0/12 and loses 4/12 vs. `aligned` (up to +15.6%) and 3/12 vs. `abi` (up to +13.4%), indicating a K codegen gap. Conversely, `abi.rs` is slightly advantaged by omitting the C-ABI slice-aliasing checks K performs (`alias.c`), though that cannot explain 13–15% synchronous regressions.

**Preserving-guarantee speedups.** Fuse `active_indices` and `level_runs` into one linear pass over `words` to eliminate indirect `words[active[at]]` loads and halve FFI calls while preserving `no_alloc`/`no_trap`; cap `ends.resize` at `scan.count + budget`; and feed `&active[start..end]` (`&[u32]`) directly to `sequence::apply`, removing `groups.seq` allocation and `u32`-to-`usize` copying.

**High-value missing tests.** Add deterministic tests for `LRO`/`RLO` overrides on isolates and `PDI` (the motivation for bits 16–20), `B` inside overflowed isolates, and `Links::Wide` fallback parity. Extend `invalid.rs` to corrupt `level_runs`/`order_runs` cursors (`count > at`, `next != u32::MAX`). Rerun the poll probe without concurrent compilation to diagnose the 55–60% `scope` (`n=2048`) max-poll regression.
