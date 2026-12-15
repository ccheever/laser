# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode263.txt, SHA-256 4bc44bef8dd287573d1b3d6bdc29f973b442c0e51ec41b4d0d34c7e86a96009d

1. **Reftable incremental builds (`laser-cli/build.rs`)**: Watching `HEAD`, `packed-refs`, and loose refs misses commits in Git `reftable` checkouts (which update `reftable/tables.list`), leaving `LASER_BUILD_REVISION` stale across rebuilds. Watch `reftable/tables.list` when present.
2. **Reproducible/hermetic builds (`laser-cli/build.rs`)**: Without an env override (plus `cargo:rerun-if-env-changed`), archive or sandboxed builds lacking `.git`/`git` cannot inject the release revision and silently embed `unknown` in `--version` and generated banners.
3. **Fingerprint gap (`laser-sunfish/build.rs`)**: `COMPILER_SRC_FINGERPRINT` omits `crates/laser-cli/build.rs`, so local edits to revision logic will not change `source=`.
4. **Git invocation (`laser-cli/build.rs`)**: Use `CARGO_MANIFEST_DIR` with `git -C` rather than `env::current_dir()`.
5. **Test gap (`reports.rs`)**: Testing in a non-Git temp directory does not verify that a *different* Git checkout in the caller's cwd is ignored.
