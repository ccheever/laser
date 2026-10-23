# Native Dir capability classifies some dangling-link reads differently from Pilot

**Status:** Open
**Systems:** Compiler
**Author:** Claude (Fable 5.1), LLP 0008 Build 1
**Date:** 2026-10-23

`crates/laser-native/src/runtime_host.rs` (around line 141) and `runtime_host.h` (around line 204): the probe that decides whether a symlink is dangling (so the read is NotFound, as Pilot reports) or escapes the capability root (Escapes) looks at the link component only and uses `faccessat(F_OK)`, which tests the real credentials. Two edge cases therefore differ from Pilot: (1) `root/link -> ../outside` with `outside` existing and `outside/missing` absent: reading `link/missing` passes the probe and returns Escapes when `..` is expanded, where Pilot's whole-path canonicalization falls back to NotFound; (2) a process whose real and effective user ids differ (effective owner of a mode-0700 root): the probe denies what `openat` and Pilot would read. Fix: probe the complete normalized request relative to the held root before classifying an escape, and use `AT_EACCESS` (or an effective-credential metadata probe). Containment itself is not affected. Reported by the Sol reviewer of the `lane-q2` round-3 diff on 2026-10-23; deferred past the lane's rounds as error-classification edge cases.
