# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/assessment236.txt, SHA-256 571cf1f77a09b0a1d429a726c83082e6991e269c636712d4e27ab16189b22a7f

**Direction Assessment**
- **000 (Regions):** Delivers logical framing and per-call observation logs across two callers. Correctly excludes read-only helpers until a no-write postcondition exists; physical disjointness and FFI remain unproved assumptions.
- **001 (Joins):** Eliminates caller path replay (65,536 structural paths in 49 nodes, 0.744 s). However, definite assignment and reachability remain in the trusted reader, and hand-authored plans rigidly mirror internal temporaries.
- **002 (Reuse):** Demonstrates frozen-engine summary reuse with kernel-checked words, clobbers, and scope. The host bridge, call-site permutation, and loader remain trusted.
- **003 (Loop fragments):** The only direction that actually changes limits inside ordinary checked loops—extending entries past 256 words via kernel-checked `Fragments.fits` and permitting retained vector addresses with `assignReg` shadowing. Single-view, counted-loop, and inline-expansion limits remain intact.

**Challenging the Rust Comparison & Beating Rust**
The Rust comparison is structurally asymmetric: on short inputs (`mixed`, 1.13–1.38×), K pays Rust-bridge dispatch overhead and strict intermediate observations, while `inline`/`native` Rust inline leaves and elide intermediate checks. K’s 257-word win (0.79–0.84×) reflects hand-tuned unrolling and alignment, while 4096/16M inputs are bandwidth-bound (~1.00–1.06×). No shipping Rust baseline exists for these constructed examples.

To beat Rust with the same guarantees, K should lower verified caller graphs directly into one machine image (eliminating FFI/bridge overhead), keep multiple live roots in registers across a checked loop, and fuse adjacent passes under an explicitly authorized commuting contract—capturing LLVM’s inlining and fusion wins without surrendering K’s bounds or event-history guarantees.

**Blocker & Advice**
- **Concrete blocker to landing as experimental work:** None. Claims match the implemented evidence, trusted boundaries are explicit, and production selection is unchanged.
- **Advice (non-blocking):** Move definite-assignment and reachability checks into Lean, avoid re-running leaf selection per linked image in `trial.py`, and test an independent author and algorithm next.
