# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 2) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:28:24Z, finished 2026-12-11T10:35:48Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen packet; all tools denied (`--deny "*"`)
**Input SHA-256:** `da4d1c4796964fef3aa797befbd60c3b53eb7046fa39e9b9e38b542b38606e15`
**Response SHA-256:** `5cb19ba4fe9793aa80ddac0ce233ac183377ffc503c2e6024e356a1dc19104aa`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass2.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 revised after Pass 1. The seat did not see the other Pass 2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Ready with minor fixes.** Confidence: **78**.

The Pass 1 forks are in the normative bullets: soundness and measurement first, Pool API and PCH deferred, statement-only `if`, 5-integer core, pure `TypedIR` `on_err_drops`, three `Arena.len` regressions, Bucket 2 as a published decision trigger. Four holes in that revised text can still produce a stale certified object, a trap-deletion regression, or an un-runnable Step 1.

### 1. The compiler fingerprint can still serve stale certified objects

`0015.002 §1` hashes the `.rs` files it sees and emits `cargo:rerun-if-changed` for those files. A new `.rs` file under a compiler crate is absent from that watch list, so Cargo keeps the old `COMPILER_SRC_FINGERPRINT`, warm CAS hits stay hits, and the new verifier or emitter never runs. The digest also has to be emitted from `OUT_DIR` (via `env!` / `include!`). Writing it into any tree the script hashes rebuilds forever.

The crate set is two different closures. The LLP 0015 disposition table hashes every `crates/laser-*/src/*.rs`. `0015.002 §1` hashes only `laser-syntax`, `laser-ir`, `laser-verify`, `laser-emit-c` (including `rt_h.rs`), and `laser-sunfish`. The closure that actually has to be covered is the dependency cone that implements parse, elaborate, drop insertion, verify, and emit, plus the `build.rs` inputs themselves. `std` has no BLAKE3, so the zero-dependency claim means a vendored hasher inside that `build.rs`.

### 2. Scalar `const` has no Tier-1 contract, so the A2 literal cleanup can put traps back

`0015.000 §1` seeds `OPCODE_ROM.len` into the octagon and specifies ROM emission, `.lsri` serialization, and early cutoff. It does not say that a scalar `const` (and an imported `pub const`) is folded to the same TypedIR immediate as the literal it replaces, and pinned as a singleton before `verify_t1`. A `static const` load leaves `[0, i32::MAX]` (or worse) where `4294967295` used to be a point. Stage 1 is at **0** `LASER_TRAP_*` sites today; `ibc_header.lsr` is part of the mandated cleanup. The exit gate needs one regression: a bounds check that deletes on a literal still deletes when that literal is a local `const` and when it is `use mod.{CONST}`, with no residual increase on the three A2 modules.

### 3. Step 1 is not an executable schedule

`0015.003` states that the 1,500-line cap blocks the `Arena.len` edits, and that `verify_t1.rs` is split into `verify_t1.rs` + `domain_ops.rs` immediately before `0015.001`. LLP 0015 §2 puts those proof edits in Step 1 and both file splits in Step 2, with ergonomics. As written, Step 1 either violates the cap or waits on a split the schedule places after it.

The same section’s citation is `0015.001 §1 & §3`. In the revised body, §2 is `on_err_drops` and §3 is the deferred Pool API. The `0015.001` revision header calls `on_err_drops` §3. The Step 1 bullets themselves list the right work (proofs, `on_err_drops`, no Pool API). The cross-references point at the deferred API and omit the drop work.

### 4. The PCH gate measures nested Clang totals and labels them as phases

`0015.002 §3` defines one empty `-O0` compile as “process spawn”, a `LASER_RT_H`-only compile as “header parse”, and full `ibc_cfg.c` as “body codegen”, then reopens PCH if header parsing alone is `> 40 ms`. Those three runs are nested totals: startup is inside the header run, and startup plus headers are inside the full run. One shot also folds page-cache and process noise into the same number (the failure mode behind the old `0.828×–1.141×` band). Exclusive medians are `T_spawn`, `T_header = T(rt_h) − T_spawn`, `T_body = T(full) − T(rt_h)`, several trials, same rule as Bucket 1/2 (`>= 100 ms` is the wrong unit for a single Clang spawn, but the median-of-5 and a stated cache state still apply). PCH stays deferred unless exclusive header time is the dominant term and above the threshold.
