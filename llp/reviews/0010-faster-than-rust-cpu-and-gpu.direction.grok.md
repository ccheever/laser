# LLP 0010 direction panel, 2026-11-09 — xAI seat

**Reviewer family:** xAI
**Provider / runtime:** grok 1.0.62; grok -p -m grok-4.7 --effort xhigh
**Reported model:** grok-4.7, effort xhigh
**Date:** 2026-11-09 (Pacific); started 2026-11-10T05:46:38Z, finished 2026-11-10T05:51:58Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; one pass on the frozen packet; Studio A; repository at fc016771110e239029adb1851521ba1087bb3282
**Input SHA-256:** `d50a38ce8658f1ed94c92885dcecde9cd51b564cb93d78c2cf5113419ba5e983`
**Response SHA-256:** `246628649c7e68fcd5b1cc5ebefa2e400175e2961fa344699233924a69698c7c`

[observed] Independent answer to the [frozen packet](0010-faster-than-rust-cpu-and-gpu.direction.panel-input.md). The seat did not see the other responses or the orchestrator's own answer. The response below is unabridged and advisory; it ratifies nothing. File links in it are absolute paths on the machine where it ran.

---

I'll read the governing LLPs and the recent results so the direction is grounded in where the project actually stands.**1. Fund proved words at the ceiling, on a decoder the product runs.**

The four-week result is a strict DEFLATE block decoder: a short declarative specification, Arm64 words proved against it in Lean, geometric-mean time at or under 1.05× a C decoder named before the search (libdeflate or zlib), run on a frozen exact2 corpus (Excord gateway captures or PNG), malformed blocks rejected by the theorem, and a C ABI the product can call.

An outsider can check that in an afternoon. UTF-8 and LZ4 already sit on simdutf and `LZ4_decompress_safe`, on formats exact2 does not decode. The live decoders are zlib and DEFLATE. This is that same proof tier — a specification, the kind UTF-8 and LZ4 have, the kind the lexer's IR self-refinement is not — on a path the product runs.

It serves fast execution and verification. Build speed and GPUs stay where they are. Unverified builds are already spent inside the system compiler. A proof this size is in the LZ4 replay class, the one a priced lever projects to about 35–45 seconds, so the campaign does not depend on the lexer's multi-hour check.

**2. Ranking**

- GPU inference next: retime the existing layer on a quiet machine, then a real model and token agreement, and only while that layer stays ahead of MLX once the 2.4× timing epochs are excluded. Dequantization and tile disjointness are proved. The float math and the vendor stack are not.
- Bulk derivations wait on a certificate for one operator. The measured generic reduction was far slower than a loop, and the device experiment expects a loss on bandwidth-bound kernels. No framework, lowering, or language change in this window.
- Cheap checking is a port of a few lane-hours so an LZ4-sized proof can be rechecked. The lexer's re-layout stays above 60 seconds on current projections. That bar is not the campaign.
- The Rust floor stays at measurement. The profiling lanes can name a later kernel. Fact emission and PGO wait.
- Stop validating clang in place of a backend. The fixed certified passes were already 8–10× behind free search.
- Stop further lexer image proofs and any new certified-optimizer search.

**3. Assumption**

The bet is that a fast DEFLATE block decoder fits the current instruction model and a local proof, as LZ4's 250 words did, and that Huffman tables and the window do not turn it into a lexer-scale induction. The cheap test is the gate the LZ4 record already used: an unverified word prototype, frozen before the held-out run. Stop if the parity-set mean is worse than 1.10× the named C decoder, or if the hot words need instruction forms the model lacks. The proof does not start before that gate.

**4. The question**

Holding all four as one target is the wrong frame for the next result. It asks one mechanism to be a fast compiler, a prover, and a GPU language. Those have come apart in the tree. Clang dominates unverified builds. The ceiling that was reached came from proved words. The certified optimizer missed it by about an order of magnitude. The GPU numbers are one synthetic layer, unofficial, with floats trusted to the driver. Keep the frame accepted on 2026-10-27: distance to hand-tuned code, the proof tier written down, the lane-hours written down, on a path a product runs. A GPU joins that headline when the ceiling is a device schedule a theorem can pin. Fast checking is the constraint that keeps proofs in the small-kernel class.

**5. Confidence: 62**
