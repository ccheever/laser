# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/opencode148.txt, SHA-256 6d38456c6a944f4b1179943eb17a2868ba2d0076871428624c59ca2ab21517d6

**Verdict**
The open-call design (`context.rs`) is compact and sound: reusing `body::emit` yields `closed run fuel = invoke (actual run fuel) fuel` by `rfl`, leaves masks, codegen, and native claims untouched, and preserves byte-identical archives and portable blocks. Two blocking issues and several hardening/test gaps remain before sign-off.

**Blocking Issues**
1. **Graph scoping / old exports (`views32.lean` under `Side::Live`):** `Export::function` emits `views32.lean` lazily via `self.has_view32`. Unlike `support.lean` (gated on `side != Side::Live`), `Side::Live` emits a second copy of `suffix32`/`first32` inside `namespace Live`. Under `--model-reference` / `--require-model-eq`, `Live.suffix32` and `Laser.Machine.Caller.suffix32` become distinct constants omitted from `used.definitions`, risking comparison failures while `Frozen` and `Live` diverge in helper scope. Emit `views32.lean` once at `Laser.Machine.Caller` scope (keeping non-`VIEW32` old export digests unchanged).
2. **Test omissions against RFC Revision:** `open_calls.rs` only string-matches `caller.lean` and relies on `rfl` replay. It omits:
   - nested loops (`invoke_turn1` inside `invoke_turn0` keeping outer `fuel` fixed),
   - an independent Lean client proof over *arbitrary* providers (including `none`/failure and swapped identical slots),
   - `--open-calls` combined with `--model-reference` / `--require-model-eq` (verifying frozen reference IDs stay unaffected and `Live.Open.M_*.F_*.binding` replays),
   - name and slot stability across an unrelated private declaration or added module.

**Optional / Hardening**
1. **Proof soundness & Pilot parity (`ForCounted` / `VIEW32`):** `SliceLoad` (`.map BitVec.toNat`), zero-extending `Cast` (`BitVec.ofNat 64`), `WrapMul`, and `domain` (`< 2^32`) are sound for narrowing-safe `u32` views. Rejecting `writes` to `iv` and `slice` matches Pilot's once-evaluated bound on read-only slices, and invariant placement inside `i < len` matches Pilot. Two boundaries: (a) Pilot charges `0` fuel on an empty `ForCounted`, whereas Lean's `iterate` returns `none` at `fuel = 0` (requiring `len + 1`)—consistent with the RFC's option-equality-at-fuel claim, but worth noting; (b) `ForCounted` does not guard against `S::Let` shadowing `iv` (low risk if IR locals are unique) and lacks negative tests (mutated range, shadowed index, `--unroll-loop` rejection, loop invariants).
2. **`has_view32` trigger:** `caller.rs` inspects only `f.params` for `VIEW32`; checking `f.locals` avoids missing `views32.lean` if a callee ever returns `Slice[u32]`.
3. **Unreachable guard:** `slots.is_empty()` in `context.rs` is unreachable because `equations` already requires a reachable packet and `context::emit` rejects selected roots; harmless as defense-in-depth.
