# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 1) — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; `codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`
**Reported model:** gpt-6-astra
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:20:06Z, finished 2026-12-11T10:25:11Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet; read-only sandbox
**Input SHA-256:** `73cc468843fb7f1d4da021a5f111c075ae82ee202e32ae071ecb56874a2d0ef1`
**Response SHA-256:** `3630cf4d2b2675b606f76dbfd0c439c5dc6ff7e9265f000bbd3f8db9a62f28a0`

[observed] Independent Pass 1 review of the [frozen Pass 1 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass1.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Not ready as written.** I see two fundamental issues. This review uses the supplied bundle; local reads were blocked.

1. **The proposed cache fingerprint still permits stale code and stale verification results.**  
   `LASER_RT_H + EMITTER_ABI_REV + Clang identity` does not identify the verifier, elaborator, or drop elaboration. For example, correcting an unsound check deletion in `verify_t1.rs` could leave this fingerprint unchanged, allowing a warm build to reuse both the old object and its successful certification. Manually bumping the emitter revision also preserves the failure mechanism behind the original ABI incident.

   **Instead:** Generate a compiler build fingerprint covering all compiler implementation and embedded runtime inputs. Bind cached verification to the exact IR, certification obligations, and checker identity; bind objects to the effective native toolchain, target, and options. Apply the same certification acceptance policy on cold and warm builds, including artifacts produced with `--allow-residuals`.

2. **The proposed pre-A1 gate turns a targeted correctness repair into an open-ended optimization and restructuring milestone.**  
   Measuring Stage 2b is necessary to qualify A2’s performance claim. Requiring it to beat Rust before A1 is a separate investment decision—especially when per-PC versus per-leader allocation could dominate the comparison. Likewise, every Rust file being below 1,000 lines goes beyond maintaining the existing 1,500-line cap. PCH work adds cache dependencies before the bundle establishes how much of the 102 ms compilation actually comes from header parsing.

   These gates could delay the still-unvalidated A1/A3 integration assumptions while improving already-working A2 code.

   **Instead:** Gate progress on cache/certification correctness, sound container verification, explicit IR cleanup, and an honest Stage-2b measurement. Split files when the planned changes need headroom. Add the immediately useful constants/ROM/bitwise features without requiring a wholesale A2 rewrite. Treat substantial benchmark regressions as a decision point; defer universal size targets, mandatory Rust parity, and PCH optimization.

| Fork | Recommendation | Confidence |
|---|---|---:|
| **1 — Expressions and integer types** | Keep `if` statement-only and retain the five-integer core for this pass. Constants, ROM tables, `~`, and integer `match` address demonstrated friction. Defer broader expression/type work on scope grounds; LL(1) alone does not require rejecting `if` expressions. | **92/100** |
| **2 — Pool access and cleanup** | Choose explicit `try_get` / `try_update` over liveness refinement. Keep existing trapping forms available. Support pure IR cleanup, with ownership/drop state defined for every propagating failure edge. | **94/100** |
| **3 — PCH versus compact C** | Defer PCH. Use straightforward C emission, measure compilation phases, and reconsider PCH only if header parsing materially dominates repeated builds. Do not promise sub-100 ms from compact emission alone. | **93/100** |
| **4 — Sequencing** | Run a trimmed correctness-and-evidence pass, then proceed to A1/A3. The four documents are useful boundaries; completing every proposed exit gate should not be the prerequisite. | **96/100** |

The core direction is sound. Revise the cache validity contract and narrow the mandatory gates before implementation.
