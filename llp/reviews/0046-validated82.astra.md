# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/validated82.txt, SHA-256 e0e33101ef725459a9cf372bb9afba0243a8307e8748d0e607a7482311307349

**Revise before implementation.** The useful feature is an explicit, reusable private call precondition. Keep its meaning narrow. A successful call establishes that the named validator returned true on those inputs. It grants no additional machine access rights.

**Critical alternate entry.** `Region::caller(name)` accepts a distinct function by name. An obligated forwarding helper could itself become the outer caller, and `caller_sample` invokes it directly through `PilotState::eval_fn`. Internal C linkage cannot prevent this. Reject obligated roots at every execution boundary, including Pilot, standalone region comparison, replay and generated exports. Restrict internal replay to captures derived from checked execution. Check calls originating in the Beam suffix of `elaborate_joined_k` or reject them.

**Author experience.** Give ordinary K and handwritten regions the same declaration on the K function. Let authors replace the body without changing callers or repeating validation. Show a diagnostic at each rejected call identifying the required predicate, mismatched argument or predecessor lacking evidence, with a suggested guard. Provide an inspection report showing which guard satisfies each call.

Implement a small forward dataflow pass over ownership-checked control flow. Intersect facts at joins, preserve incoming facts through loops where loans remain stable, and prevent circular forwarding from manufacturing evidence. Require validators to have transitively restricted effects. Check the final executable call graph for newly introduced edges.

**Challenge the economics.** The 23% result removes two scans. This trial can reuse geometry alone and still owes the first validation. Integrated savings from removing geometry are roughly 3.3–3.5%. Calling `visit` twice demonstrates plumbing, not demand.

Benchmark two genuinely different consumers sharing one graph against safe Rust with a private validated wrapper, specialized Rust and shipping Rust. Give each equivalent construction, admission, scratch initialization and reuse opportunities. Measure linked guard counts, paired timings, memory and code size. K already trails specialized Rust by 2.4–3.4% integrated.

To pursue a win, accumulate the use summary and active-lane count during construction, then specialize the handwritten traversal to skip inactive work while preserving pass semantics, fuel and ownership. Give Rust the same algorithm.

If real consumers require validation across separate exported calls, change direction toward an opaque loan-bound validated view. This lexical protocol cannot serve that workload.
