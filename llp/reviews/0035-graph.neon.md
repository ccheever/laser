# LLP 0035 layout graph review — Neon via OpenRouter (google/gemini-4-neon)

**Date:** 2026-12-12
**Method:** Independent read-only review. The first packet ended at the binding regression heading because of a packaging error. This review covers the research and proposals only.
**Input:** Laser-Graph.nE1EHG/panel/graph.txt, SHA-256 305126ef32b7ac4416307a1b81b8d910bf08378e469cc2d00ac5dc379ce31d95
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Verdict & Second-Pass Decision**
Keep Exact3 on Rust; this review cannot ratify or authorize shipping. Approve a bounded library-only second pass before any K changes: implement bounded internal-job prefixing in both K and matched Rust, credit a queued parent’s FIFO slot when reserving child space, and adopt the unified step/result protocol. Defer LLP 0035.000, 0035.001, 0035.002, and 0034.005; no K syntax change is justified.

**Rust Comparisons & Beating Rust**
Both Rust comparisons are asymmetric. Against shipping Rust, K’s −20.5% 64-key gain mixes table layout with an unfair shortcut: shipping Rust pays for bounded 4,096-entry chunked deques with reclamation, while K uses a contiguous high-water queue. Against matched safe Rust, K pays unisolated per-step ABI crossings, `RefCell` borrows, copy-out buffers, and 105 runtime checks, while matched Rust inlines with direct references, `Vec`, and lazy boxing. K can beat optimized Rust without weakening guarantees by amortizing crossings (prefixing), Lean-eliding checks Rust keeps, private chunked/columnar layouts (0034.005), and later safe LTO (0035.002) or read-only borrows.

**Prioritized Objections & Discriminating Tests**
1. **Parent-slot credit & prefix protocol (Critical):** Crediting a queued parent’s slot before committing children risks losing or overwriting the parent on growth refusal or wraparound. Prefixing risks overcharging budgets, running past a host callback, or leaking half-published state under callback panics/reentrancy (outside K’s transaction). *Test:* Fill a wrapped ring to 0 spare cells with a 2-child queued parent, force growth refusal, and assert the parent stays at head with intact holds; run prefix drains (budgets 0, 1, *k*) hitting a callback that panics or re-enqueues, checking step counts, FIFO order, and payload cleanup.
2. **Bounded growth & retention (High):** The contiguous queue retains high-water backing (180 KiB) and moves O(*N*) cells on resize, missing Rust’s bounded chunk movement and reclamation; step limits also ignore allocator and hash-chain latency. *Test:* Spike to 16,384 queued tasks, drain to 1, and repeat; assert worst-case push copies ≤4,096 and post-drain backing returns near idle baseline.
3. **Confounded performance attribution (High):** Burst (+26.2% shipping, +21.4% matched) and mixed (+12.2%, +27.2%) conflate per-step crossing overhead with codegen and storage. *Test:* Benchmark prefix-draining K against inlined and out-of-line matched Rust with identical prefixing and queue mechanics across burst, mixed, 64-key, and incremental workloads.
4. **Boundary ergonomics & tag drift (Medium):** Manual K/Rust FIFO tags, status codes, presence bits, and copy-out buffers are fragile and worsen under a richer step/result protocol. *Test:* Flip one tag or status discriminant on either side and require automated build/binding failure; reopen 0035.001 only if step/result friction survives prefixing.

**Minimum Fixes, Adoption Gates & Confidence**
*Minimum fixes (pass 2):* parent-credit refusal/wrap tests, prefix budget/callback-stop/reentrancy tests, mirrored Rust prefixing with out-of-line control, and tag-sync assertions. *Adoption gates:* bounded chunked queue with reclamation, parity/win vs both Rust baselines across all workloads (reserved confirmation run), and a host-unwind/refusal contract. *Confidence:* High (85%) on keeping Rust, retention gaps, and comparison flaws; moderate (65%) that prefixing closes the burst/mixed deficit.
