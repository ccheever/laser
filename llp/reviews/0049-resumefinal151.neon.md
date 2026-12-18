# LLP 0049.017.008, Resuming an edit — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumefinal151.txt, SHA-256 9c7000f80664e0f2cca806b332c5b764ce8f94a2986ef9e70becfa64e9d304aa

**Verdict: No material correctness defects found.** Within the stated trusted base and test-only scope, the compiler changes, ARM64 store model, and Lean proofs are sound and connect end-to-end.

### Proof Connection & Admissibility
- **Image → Graph → Guard:** `check.py` binds `Direct.trial.words` to the linked leaf bytes (`theorem image`), `Arm.decoded` decodes those exact words (`decide +kernel`), and `Main.connected` establishes `Direct.ConnectedTo route expect`—connecting `Direct.caller`'s guard, `Direct.portable`, and `Arm.run` across all `valid` inputs and arbitrary initial `Q` registers.
- **Guard → Nested Clients → Output State:** `Main.provides` discharges `Provides (action op) connected.service.invoke` using `Fits → valid`. `Clients.last` proves `Direct.client1.apply` (`last`) through `K.Client.enter_apply` and `Clients.splitApply` (`split`), preserving the full output heap (`walk`) and distinguishing all four sentinel outcomes from data. `Main.application` and `Main.contents` (`Describes`) instantiate this with `connected.service` using only standard Lean axioms.
- **ARM64 `STR Wt, [Xn], #4`:** `0xb8004400` with mask `0xfffffc00` and `d < 16`, `a < 16`, `d != a` matches post-indexed `+4` 32-bit store and excludes writeback/data overlap and `sp`/`wzr`. `Arm.step .store` enforces `j = edit`, bounds `i < (v j).len`, low-word `.w` reads, +1 word writeback, and heap update.

### Compiler Validation & Semantics (`clients.rs`, `EditClient.lean`)
- **No unsafe acceptance:** Nested callees resolve by IR `FunctionId` against `earlier` only (rejecting forward calls, recursion, unlisted dependencies, and `caller` as client). Exact local types, parameter modes, `u32` return width (matching `f.wide = false` and `a.status < limit` in `K.resume`), `is_try: false`, and empty `on_err_drops` are enforced.
- **No silently lost write:** `K.resume` threads `a.heap` back into the caller frame while keeping caller locals/views intact.
- **No broken well-typed case:** Restricting `ctx.caller` arguments to slices prevents misquoting scalars as view indices in `K.call`.

### Minor Non-Blocking Note
- `Clients.splitApply` proves `Direct.client0` (`split`) only for `Fits s d` and `k ≤ s.len`; `split`'s own rejection paths (`d.len < s.len`, `s.len < k`) are tested by `oracle.rs` but not proved in Lean (`last` proves its own rejection paths before calling `split`).
