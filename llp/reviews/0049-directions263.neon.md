# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/directions263.txt, SHA-256 247d4a0e486db548796a9099bb33e34bdfa6ba6229ed2e1bae814e546840a653

**Blockers First**
1. **Unconnected semantics:** `Walking.lean` verifies the tail loop in isolation, disconnected from the bulk `Groups.lean` phase and caller preconditions. A word-granular total memory model also ignores byte aliasing, alignment, and faults—leaving a soundness gap versus real hardware and Rust.
2. **Missing falsifier:** An 84-line rule required 530 lines of client code and ~500 MB RAM for one loop. The plan lacks a hard kill criterion if library-generated proofs fail to cut author effort or exceed checker budgets.
3. **Misattribution & overfitting:** Pivoting to Ultra’s *known* two-column early exit risks overfitting. Furthermore, O3’s liveness gains were conflated with guard removal (unresolved in 9/9 cases, with evaluation-input leakage), and K’s noisy 1.25s replay cannot proxy the 200-edit p95 target.

**Does O Evidence Favor Moving Now?**
No. O5’s authors recommend ending its standalone trial; O3 lost 9/9 to matched optimized Rust; O4’s `gap15` win failed on `gap16`; Astra tied tuned Rust (1.01–1.02x); Fable’s loop check omits timed workers; and Neon’s general certificate generation remains open. Retain the 60/25/15 split and keep Rust in production.

**Challenging Rust & How K Can Beat It**
Beating *shipping* Rust (e.g., Astra’s 0.58x) is a weak baseline when *tuned* Rust matches or wins. To beat tuned Rust with equal guarantees, K must exploit what safe Rust/LLVM cannot: verified cross-boundary invariants (disjointness, valid UTF-8, exact bounds) that eliminate runtime guards, custom calling conventions, and safe instruction schedules LLVM conservatively blocks—without `unsafe`.

**More General Solution, Transfer & Concrete Tests**
Replace hand-written `Cycle` equations with a library-level symbolic stepper that auto-discharges straight-line frames and register liveness, leaving authors only loop invariants. Highest-value transfer: pair K’s linked-binary checker with O2’s untrusted-scheduler separation on an **unfamiliar, end-to-end** workload.

*Concrete tests:* (1) stitch bulk and tail loops from caller entry; (2) test a shared join reading a clobbered flag; (3) add a byte-alias negative control; (4) benchmark against tuned Rust on hidden inputs.
