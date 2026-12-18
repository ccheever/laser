# LLP 0049.019.001, Public machine procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entrycode153.txt, SHA-256 f27b9d724492593043a7a17369fbc15832033226e825e08a5b89312a839001aa

No silent miscompile or false proof was found in the Lean decoder, 64→32-bit `projection`, `bounded_of_guarded`, `portable`/`machine` trace equivalence, or no-fallback selection path. Three concrete issues remain in target gating and Mach-O linked-entry checking:

1. **Medium — Host-arch / assembler target gap (`prove_asm.rs`, `entry.rs`)**
   - `prove_asm.rs` checks `!cfg!(target_os = "macos")` without checking `cfg!(target_arch = "aarch64")`, and `entry.rs::object` invokes `clang -c` without `-arch arm64`.
   - *Counterexample*: Running on `x86_64-apple-darwin` passes the OS check, assembles Arm64 `.long` words into an x86_64 Mach-O object, and records `"target":"arm64-apple-darwin"` in `selection.json`.
   - *Fix*: Gate on `cfg!(all(target_os = "macos", target_arch = "aarch64"))` and pass `-arch arm64` (or `-target arm64-apple-darwin`) to `clang`.

2. **Medium — `N_SYMBOL_RESOLVER` bypass in linked-entry check (`entry()`)**
   - `sym[6] & 0x80 != 0` rejects `N_WEAK_DEF` (`0x0080`), but ignores `sym[7]` (high byte of `n_desc`), including `N_SYMBOL_RESOLVER` (`0x0100`).
   - *Counterexample*: A linked Mach-O whose strong `__text` symbol `_laser_deposit` has `n_type = 0x0f`, `n_desc = 0x0100`, and matching bytes passes `--require-linked-entries`, yet dyld executes it as a resolver to redirect calls to a different implementation.
   - *Fix*: Read the full `u16` `n_desc` and reject `n_desc & 0x0180 != 0` (`N_WEAK_DEF | N_SYMBOL_RESOLVER`).

3. **Low — False rejection on debug-linked binaries (`entry()`)**
   - The first symbol loop rejects any same-name record with `sym[4] != 0x0f` without skipping STAB entries (`sym[4] & 0xe0 != 0`).
   - *Counterexample*: A binary linked with `-g` containing an `N_FUN` (`0x24`) STAB record named `_laser_deposit` is rejected by `--require-linked-entries`.
   - *Fix*: `if sym[4] & 0xe0 != 0 { continue; }` before the `sym[4] != 0x0f` check.
