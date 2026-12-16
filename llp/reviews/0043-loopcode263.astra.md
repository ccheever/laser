# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode263.txt, SHA-256 4bc44bef8dd287573d1b3d6bdc29f973b442c0e51ec41b4d0d34c7e86a96009d

- **Stale source fingerprint.** The existing fingerprint excludes `crates/laser-cli/build.rs`. Local edits to revision discovery can change reported provenance without changing `source=`. Include and watch that file.
- **Stale incremental revision.** When Git is unavailable or metadata is absent, only `build.rs` is watched. Restoring Git or initializing a checkout can leave `unknown` cached. Add invalidation coverage and test rebuilding without cleaning.
- **Circular test oracle.** Both assertions derive the expected revision from the same build-script output. Independently compare against checkout HEAD, then advance a packed branch in a linked worktree and rebuild.
- **Benchmark attribution.** Removing subprocess startup can improve K compilation timings. Measure CLI overhead separately from equivalent optimized Rust workloads while retaining verification and ownership checks.
