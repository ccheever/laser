# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 1) — xAI panel review

**Reviewer family:** xAI
**Provider / runtime:** Grok CLI; `grok -p ... -m grok-4.7 --reasoning-effort xhigh --deny "*" --no-subagents --no-plan`
**Reported model:** grok-4.7
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:20:07Z, finished 2026-12-11T10:24:32Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet; all tools denied (`--deny "*"`)
**Input SHA-256:** `73cc468843fb7f1d4da021a5f111c075ae82ee202e32ae071ecb56874a2d0ef1`
**Response SHA-256:** `a7f621be2792d5cbdee0b1c75d3d0aa231dc7748c24b8a14f3a25eaa841c1b71`

[observed] Independent Pass 1 review of the [frozen Pass 1 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass1.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

I'll review the LLP 0015 bundle against the code it cites, and only flag issues that would change the design.The bundle is not ready to implement as written. The stale-cache hole, the Pool API, and the Arena exit gate do not follow from the evidence in LLP 0015, and the PCH work and the Bucket 2 performance gate would spend the pre-A1 window on the wrong constraints. This review takes the `[observed]` claims as given.

## 1. The warm path still trusts a fingerprint that does not cover verification

`SunfishCache::build_module_object` already skips `verify_module` on a CAS hit. LLP 0015.002 then stores `certify_ok` in that trace and keys the cache on `BLAKE3(LASER_RT_H || EMITTER_ABI_REV || clang_version_line)`.

That hash does not determine the verification result. A change to `verify_t1.rs` (the Arena fix in this same bundle) still replays a cached pass. `EMITTER_ABI_REV` is also a manual bump, which is how `compiler_ver` stayed `"laserc-v2-p1"` across the `LaserArena` layout change.

Hash, automatically, every input that affects emitted code or certify results: the `LASER_RT_H` bytes, the emit sources, the verify sources, and the Clang version line. Replay `certify_ok` only when that fingerprint matches.

## 2. The two Pool designs and the Bucket 2 gate cannot be true together

`Handle[T]` is a copyable generation-tagged value, and A2 already stores it in `Arena[Handle[BlockState]]`. A Tier-1 set of live locals is unsound once a handle is copied, reloaded, or the pool is mutated across a call. Flow refinement will not delete the six `Pool` traps on the A2 pattern.

`try_get(h, out dst) -> bool` and `try_update -> bool` do the dynamic check, and they also copy the 40-byte `BlockState` and let the caller ignore a false result. LLP 0015.003 then says a value-copied `BlockState` is a likely reason Bucket 2 misses Rust, and it requires that to be fixed before A1. The same pass would freeze the copy into `ibc_cfg.lsr` and then demand it be removed.

Use one dynamic operation with a mandatory `fail` edge, so the success path receives an initialized value and the error path is the normal `on_err_drops` path. Keep the generation check in the runtime on every call. Leave `is_live` typestate out of Tier-1. Drop the “fix the copy before A1” clause until a profile says the copy dominates.

`on_err_drops: Vec<LocalId>` on the error edge of a failing call, with `emit_live_container_cleanup` deleted, is the right restoration of the LLP 0014 rule. Do that part.

## 3. Reseeding `len` to `[0, i32::MAX]` does not delete the six Arena traps

LLP 0015’s own cause is unisolated: missing parameter bounds, or widening havoc of `ji`, or `jumps.len` not known non-negative after a push. The six sites are three different proofs: a loop predicate before a later havoc of `len`, the else-branch of `if idx >= len { fail }`, and both conjuncts from the negation of `||`. LLP 0015.001 specifies only “also reseed `vmap.len_var`” and then sets the exit gate at zero `LASER_TRAP_*` sites.

Interval non-negativity does not restore `ji - len <= -1` if loop-header havoc drops constraints on `len` and the transfer function does not replay the branch predicate. That exit gate will either fail or invite a special-case deletion that is unsound on the next unguarded `get`.

Keep the `[0, i32::MAX]` seed. Add one regression per site that names the fact required at the `get`, and land whatever transfer actually discharges those tests.

## 4. A cached PCH aims at an unmeasured 102 ms and reopens a stale-binary cache

The 102 ms figure is the whole cold `clang -O0` of a 1,480-line `ibc_cfg.c`. The RFC treats the prepended 442-line runtime header as the cause and estimates about 40 lines of cache logic to get under 70 ms.

A Clang PCH is valid only for the same compiler, the same flags, the same include set, and a compatible working directory, and it goes stale when `<stdlib.h>` or `<string.h>` changes. The proposed key `(fingerprint, opt_flag, sanitize)` plus `LASER_RT_H` misses system headers and full flag parity. Process startup and codegen of the module body are each large enough to leave the build over 70 ms after a perfect header cache.

Keep `--emit-abi` as self-contained C. Split one incremental build into startup, header parse, and codegen before any PCH work. Adopt a PCH only if header parse is the dominant slice, with system-header identity and the full flag vector in the key.

## 5. The Bucket 2 gate blocks A1 on an algorithmic gap this pass does not close

A2’s correctness result stands: 0/10,000 diffs, 0 observed traps, 50/50 Stage-1 checks deleted. Publishing a `Pool`-heavy bucket with ≥ 100 ms samples is the right correction to the `0.933×` number. Requiring that bucket to be `≤ 1.0×` Rust, or a Pool allocation redesign, before A1 starts, ties IBSL and seam tokens to per-PC slots and 40-byte copies. The “every hand-written `.rs` file in `crates/` ≤ 1,000 lines” exit line is also wider than the two files that are actually against the cap (`parser.rs` at 1,488, `verify_t1.rs` at 1,424).

Run Bucket 2 and publish the ratio. Split `parser.rs` and `verify_t1.rs` in the edits that touch them. Start A1 once consts exist. Schedule integer `match` immediately before A3.

## Forks

**Fork 1.** Statement-only `if`. Confidence 78. Keep `u8/i32/u32/i64/u64`. Confidence 70, on the RFC’s claim that IBSL v1 fields are 1/4/8 bytes and the header is parsed with `read_u16_le`. Re-open 16-bit types on the first A1 `repr_c` field that is actually 16 bits.

**Fork 2.** Dynamic generation check with a mandatory `fail` edge. Confidence 86. `is_live` flow refinement is the wrong mechanism for this handle representation. Confidence 84 that `try_get`/`try_update -> bool` is the wrong surface. `on_err_drops` on the error edge only: do it. Confidence 84.

**Fork 3.** Defer the PCH. Confidence 82. Land the automatic fingerprint and the certify trace first. Those are soundness. The `< 80 ms` gate is not supported by a single 108 ms end-to-end clang time.

**Fork 4.** Do not run all four RFCs before A1. Confidence 85. Before A1, do the fingerprint (including verify), the certify trace, scalar `const` plus one ROM `Slice[u8]` plus `~`, `on_err_drops`, the per-site Arena proof tests, and the parser/verify splits those edits require. Defer PCH, `if` expressions, extra integer widths, the all-files line cap, and the Bucket 2 pass/fail gate. Integer `match` → C `switch` is real IR, tier-1, pilot, and emit work; put it directly ahead of A3.

**Ready?** Not ready. The trimmed subset above is ready with minor fixes once the Pool operation is the dynamic `fail`-edge form and the Sunfish fingerprint includes the verifier.
