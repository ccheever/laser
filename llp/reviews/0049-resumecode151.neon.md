# LLP 0049.017.008, Resuming an edit — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/resumecode151.txt, SHA-256 5c46df42962a5bc9ed3662c74dd7e301aa5c13ecb5ebf3809b212aeadaa1fa10

### Material Findings

1. **`InOut` (`edit`) scalar parameters silently lose write-back (`clients.rs:257-269`)**: `client_value_input` maps any non-slice `U32` parameter to `.scalar` without checking `!p.edit` / `mode == ParamMode::In` (and for slices does not verify `f.locals[i].mode` matches `ParamMode::In`/`InOut` and `writable`, unlike `statement`). A client taking `edit x: u32` would be accepted and modeled as pass-by-value, silently dropping the scalar mutation effect.
2. **Client return type not validated against `U32 | U64` (`clients.rs:238-286`)**: `client_value_input` emits `wide := (f.ret_ty == U64)` without asserting `matches!(f.ret_ty, U32 | U64)`. If `self.caller` permits any other return type (e.g., `BOOL`, which `f.locals` allows), it is silently misclassified as narrow `u32` (`wide = false`).
3. **Deduplication uses raw strings instead of IR identity (`clients.rs:235-239`)**: Nested calls resolve by `f.id`, but `seen.insert(id)` deduplicates on the raw `&str` token. Deduplicate on `f.id` so any whitespace/alias accepted by `self.caller` cannot emit duplicate slots.
4. **`Client.enter_apply` cannot be used in hook-quantified proofs (`EditClient.lean:173-179`)**: `Client.apply` and `Client.enter_apply` are restricted to `svc : Service p c`, whereas the RFC and `Resume.split` quantify over an arbitrary `hook : K.Hook` satisfying `Provides f hook`. Parameterizing `apply` (or an underlying helper) over `Hook` allows proving nested callers generically via `enter_apply` before instantiating with `Client.substitute`.

### Checked & Sound

- **ARM64 post-index W store (`EditOutcome.lean`)**: Opcode `0xb8004400` / mask `0xfffffc00` with `d < 16`, `a < 16`, `d != a` matches `STR Wt, [Xn], #4`. `step` enforces `j = edit`, `i < (v j).len`, low-word `.w` read (rejecting `.undef`/`.ptr`), `+1` word writeback, and heap update without breaking `Arm.uniqueRun`.
- **Nested client semantics (`EditClient.lean`, `clients.rs`)**: `Client.enter`/`resume` isolate child locals/views, thread `a.heap` into the resumed state (no stale heap), enforce `f.wide = false` and `a.status < limit`, fail on `none` or unfinished `.more`, preserve `Client.substitute`, and reject recursion, forward/unlisted calls, `is_try`, `on_err_drops`, non-local args, and `u64` nested callees.
