# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/useafter46.txt, SHA-256 9632b91b51c741c959ed0570df18dc893b148cf55eff83783b67c191359d5169

**1. Comparisons & Evidence Quality**
The `shipping-graph` (0.37–0.38x) and `typed-graph` (0.55–0.57x) wins are misleading for production applicability. `initializer.rs` already owns decoded `Vec<DecodedInst>` for pattern matching; on that real workload (`ready-graph`), K is 1.99–2.02x slower. Moreover, every function in both apps is 100% distinct (66/66, 47/47), leaving the duplicate short-circuit untested in timings. Against the fair no-allocation bytes-only control (`flat::read`), K loses everywhere: `matched-graph` 1.68–1.71x, `matched-named` 1.37–1.38x, `matched-placed` 1.40–1.41x.

**2. Per-Trial Review & Decisions**
- **LLP 0045.001 (Cache-use consumer) — Revise:** Oracle coverage (all 256 wires, 14 cache forms, error precedence) and `no_alloc` certification are strong, but hardcoding 7 opcodes and final-byte offsets couples the consumer to wire layout outside `decode.lsrk`. Retain as a benchmark harness only; add duplicate-heavy workloads and derive cache-index metadata from the spec.
- **LLP 0045.001.000 (`r.op in (...)`) — Revise:** Ergonomic and pure today (`FieldGet`), but token-level expansion in `predicates.rs` is fragile: `i >= 3` misclassifies valid expressions at `i == 2`, and `tokens[start - 1]` risks underflow if `start == 0`. Move expansion to the AST after parsing, fix boundary checks, and keep the private-record diagnostic fix.
- **LLP 0046.021 (`--inline-record` + `--asm`) — Withdraw:** All speedup comes from inlining (`graph-named` 0.79–0.80x), not assembly. `placed` is slower than portable `named` (`named-placed` 1.03x), forfeits Lean verification (`lean_ir: None`), strips `certify no_alloc`, breaks module ownership via manual merging, and bloats `_cache_use` (500B/26 SP refs → 1556B/70 SP refs).

**3. How K Can Beat Rust with the Same Guarantees**
Rust’s `matched` wins because LLVM eliminates dead operand decoding after inlining `flat::read`. K’s `named`/`placed` force all 51 runtime checks (`checks_elided: 0`), preventing dead-code elimination of unused operand paths (as `mismatch()` confirms, dead-field faults still execute) and keeping 63–70 SP references plus a `___stack_chk_fail` canary for `seen[256]`. K can beat Rust while keeping memory safety and `no_alloc` by:
1. Running Lean check elision *before* cross-module inlining and SROA/DCE so proven-safe dead operand paths vanish completely.
2. Replacing `FixedArray[u8,256]` with a 4×`u64` bitset to eliminate the stack frame and canary.
3. Packing a 1-bit cache-operand flag into `TABLE` to replace the 7-way opcode chain.

**4. Most Useful Next Step for K**
Cross-module inlining with Lean-certified check elision and dead-field SROA—preserving module ownership and `certify no_alloc` without manual flattening or `--asm`.
