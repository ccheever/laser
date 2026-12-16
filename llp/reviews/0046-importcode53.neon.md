# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/importcode53.txt, SHA-256 a538ed25d1b4bbea1e8e61f0609bea2943cd2c5b4af6e6ed6a2aecf971c7c052

### Code Review — LLP 0046.022

**1. High — Unchecked `Slice` element types & cross-module `RecordId` equality (`emit/inline_import.rs`)**
- `visit` allows `Ty::Slice { .. }` without constraining element types, admitting slices of private records, sums, or fixed arrays.
- `select` checks non-return params via `*ty == param.ty`, comparing module-local `RecordId`/`SumId` across modules. Matching numeric IDs for different records in a `Slice[Record]` parameter pass silently—producing ABI mismatch/silent wrong code (or undefined C typedefs).
- *Regression:* Provider taking `Slice[RecA]` (`RecordId(0)`) imported where `RecordId(0)` is `RecB`; helper with a `Slice[PrivateRec]` local.

**2. High — Verification bypass on deferred callers (`program.rs`, `inline_import.rs`)**
- `build_k_with_deferred_objects` drops `replay.certify_ok` when returning `(None, replay.mask)` for deferred callers. Non-deferred modules fail at `if !art.certify_ok`, whereas uncertified deferred callers silently publish `"ok":true`.
- *Regression:* Deferred caller where `check_replay` returns `Ok(false)` must fail the build.

**3. Medium — Linkage collision with empty `--symbol-prefix` (`emit/inline_import.rs`)**
- With `prefix == ""`, `private` (`"KkCopied_"`) is not disjoint from unprefixed caller functions, imports, or ROMs; only `caller.records`/`sums` are checked.
- *Regression:* Caller defining `KkCopied_<callee>` under default empty prefix.

**4. Medium — Helper contracts & CLI/staging hazards (`emit/inline_import.rs`, `build_cmd.rs`, `inline_import.rs`)**
- `visit` skips `requires`/`ensures` checks on private helpers.
- `build_cmd.rs` calls `lean_bin.as_deref().unwrap()`; staging uses `.laser-inline-{pid}` (PID collision) with a TOCTOU race between `dir.try_exists()` and `fs::rename(&out, dir)`.
- *Regression:* Private helper with `requires:`; concurrent builds; missing `lean` binary.

### Challenging Rust Comparisons & How K Can Beat Rust

Private C copying only recovers cross-module inlining that shipping Rust already gets via `#[inline]`/LTO without a manual flag or code duplication. Matching call overhead alone will not beat optimized Rust while K retains `status`+out-pointer ceremony and redundant post-decode checks.

To beat Rust with identical guarantees, K should exploit what Rust/LLVM cannot prove:
1. **Verified postconditions across the inline boundary:** Allow Lean-proved `ensures:` on `decode_inst` (`r.status == 0 ==> 1 <= r.width <= code.len - pc`) to delete caller guards and slice bounds checks.
2. **Trap-free CFG:** Lean-elided bounds/overflow traps remove panic branches that restrict LLVM scheduling and register allocation in Rust.
