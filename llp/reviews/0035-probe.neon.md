# LLP 0035 combined constraint lookup — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, medium effort, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the combined probe, its measurements and proposed code generation trials in LLP 0035 and 0035.002. Rejection handling and the ID-only experiment followed this review.
**Input:** Laser-Probe.eUc4Wf/panel/probe.txt, SHA-256 eb536337971cdc21f56529cb9e6258b5abbdd00610e26c19d24e9a444f9e2821

**Advisory Design Review: LLP 0035 Follow-up & RFC 0035.002**

**1. Ambiguous Sentinel & Duplicated Layout (Correctness/Ergonomics)**
- *Observed:* `probe` returns `NONE` for both misses and malformed inputs (`len` mismatch or `deps[6] > u32::MAX`), leaving `words`/`tag` untouched. The adapter zero-initializes `Prepared` and treats any `NONE` as a valid miss payload; field order is duplicated across four slices.
- *Proposal:* Return a distinct validation error rather than overloading `NONE` so invalid calls cannot leak zeroed keys into `insert_key`. Replace the four slices with typed structs or fixed-size buffers to eliminate length checks and field-order drift.

**2. Hidden `borrow_mut` on Read-Only Probe (Ownership/Speed)**
- *Observed:* `Store::probe(&self, ...)` calls `self.0.0.borrow_mut().probe(...)` (visible in arm64 as `mov x8, #-1` plus lifecycle checks), though `probe` takes no holds and never mutates graph state.
- *Proposal:* Support a shared (`&self`) K method binding when only `edit` output slices are written, eliminating interior-mutability panic risk and `RefCell` write-lock overhead.

**3. Unconditional Output Writes (Faster K)**
- *Observed:* `probe` writes all 10 output words before `find(...)`, even when `cold.rs` discards `.0` (`probe_space(...).1?`) or `job.rs` takes a node-cache hit.
- *Proposal:* Have `find` read `key.value` directly and provide a hit-only probe for `cold.rs` (or defer output writes until miss/node-cache-miss), avoiding wasted stores while preserving ownership guarantees.

**4. Challenge to the Rust Comparison**
- *Observed:* `joinedR` is +40.9% slower than `original` on `miss` and +21.2% on `half`, yet −30.8% faster on `edges` and −27.1% on `burst`; `joinedK` trails `joinedR` by 6%–22% across targeted and stress workloads.
- *Challenge:* This conflates packed-key miss overhead (causing `joinedR`'s +41% regression vs `original`), boundary marshaling (`encode`, `RefCell`, slice checks), and K codegen. Comparing `joinedK` directly to `joinedR` overstates K's core execution cost.
- *Proposal:* Add a Rust baseline behind the same packed-slice/`RefCell` boundary to isolate true K codegen cost.

**5. Challenge to the Codegen Inference**
- *Observed:* `joinedK` eliminates `laser_space_key` and inlines `laser_normalize`, yet improves over `splitK` by only 5%–10% in microbenchmarks (`wide`/`miss` cross zero) and 0% across all seven integrated/stress workloads, while still trailing `joinedR` by ~20% on `hot`/`mixed`/`burst`.
- *Challenge:* Blaming `Key::default()` zero-init or `laser_normalize` inlining in `splitK` is unsupported: `joinedK` still zeros `Prepared` and retains a ~20% gap to `joinedR` after inlining.
- *Proposal:* Skip the `MaybeUninit` test for `space_key`; profile `joinedK` vs `joinedR` on `hot`/`mixed`/`burst` to locate the actual ~20% bottleneck.
