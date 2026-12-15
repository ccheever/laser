# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode301.txt, SHA-256 7ed466de8fbaf51a3c737e2d63af1590dadc56882dc289416dd2221fa5f17a5e

**Correctness & compatibility issues:**
1. **Unchecked verification (`test_cmd::compare`)**: `laser_verify::verify_module(m)` runs on each module without subsequently checking `m.has_errors()`. Verifier errors can silently proceed into Pilot and C emission instead of rejecting the entry, risking accidental success or misclassified invalidation.
2. **`--target` dropped on imported entries (`test_cmd::load`)**: `opts.target` is passed to `elaborate_input` only when `!file_has_imports(p)`. Entries with imports call `load_program_from_disk_with_std(p, opts.std_dir)` without target width, breaking target consistency and `pointer_width` reporting.
3. **Option & accounting edge cases**: `options()` rejects `--std-dir=<path>` (`value.is_none()`), unlike `--target=`, `--pilot-fuel=`, and `--native-timeout-ms=`. In `compare()`, `total.exhausted` increments during Pilot before `native::run`, leaking fuel-exhausted counts from entries later invalidated by native failure or timeout.
4. **Native output parsing (`native::rows`)**: `u32`/`i128` `parse()` accepts leading `+` signs, and `str::lines()` silently tolerates `\r\n` or missing trailing newlines.

**Omitted test coverage:**
- `--native-timeout-ms` expiry, child termination, continuation to later entries, and scratch-directory cleanup (required by 0043.026.001).
- Ordinary text-mode output (summaries, stderr entry errors, multi-file failure paths).
- Symlink duplicate rejection, dangling/unreadable paths, and non-UTF-8 arguments.
- `.lsr` Beam entries, `--std-dir`, and separate directories with colliding file stems or providers.
