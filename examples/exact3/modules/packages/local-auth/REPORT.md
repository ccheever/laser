# Local authentication, keyboard and authentication sessions

All three packages reached runtime integration. K owns the decisions described below. Six source files still need host storage and typed projections, so none is marked complete. The three Rust test files remain unchanged and are marked replayed. Each package README maps all public items and counts the harness and adapter separately.

## Coverage at the highest evidenced rung

Rung | Files | Rust lines | Status
---|---:|---:|---
1 | 0 | 0 | All builds went on to replay
2 | 0 | 0 | All replays went on to integration
3 | 9 | 3,652 | 6 partial sources (2,108 lines) and 3 replayed tests (1,544 lines)
4 | 0 | 0 | Independent review belongs to the coordinator

Package | Lines | Lean approved / residual | Rust vectors | Three-arm and Wasm each | Targeted refused | Sampled refused | Package passed
---|---:|---:|---:|---:|---:|---:|---:
local-auth | 1,018 | 125 / 78 | 68 | 78 | 17 | 120 / 120 | 3
keyboard | 1,019 | 37 / 53 | 38 | 45 | 15 | 118 / 120 | 8
auth-session | 1,615 | 246 / 164 | 129 | 142 | 37 | 119 / 120 | 8
Total | 3,652 | 408 / 295 | 235 | 265 | 69 | 357 / 360 | 19

Run each package's check.sh from the lane environment, then check.sh bench. The runner compares the Rust reference and runtime adapter with the same committed vectors including schema bytes. The other 30 checks probe private state, refusal, capacity, cancellation, error tags and order. Native release, forced ASan/UBSan and Pilot agree. Node runs the same cases in a Lean-checked Wasm build. Each mutation sample takes 40 faults per implementation file with seed 1. Two keyboard edits write an unchanged value at equality. The third edit affects a zero length that base_quote cannot return. The mutation-survivors.tsv files give exact rows and reasons. No sample timed out. Unsampled changes may expose more gaps.

The unmodified baseline Cargo run passed 60 with 23 ignored. Each adapted run replaces only one package's two source files in a scratch mirror, retaining its tests and the other packages. The exact-module-registry dependent passed 41 with 23 ignored on each of three runs. These are the same 41 cases. The full three-package substitution has not been tested together. The macOS-only ignored Swift driver is excluded on Linux. Its URL inputs are included in the validator replay.

Exact3 is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. Rust is 1.100.1 (20ddd0171 2026-11-25). The installed Laser exhibited Update 2's LSR0102 behavior while the environment still exported dc92ac9b. Evidence records the coordinator's announced revision 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe, the environment pin and the digest of the actual executable. The digest identifies the binary directly. Each evidence.json includes commands, build inputs and counts.

## Ownership and blockers

- Local authentication controls foreground and gesture checks, capability and prompt selection, store requests, error classification, counts and teardown in K. The Rust evaluator, scoped store backend, door and reducer retain their own state. Tests use an in-memory backend.
- Keyboard keeps the pending observation, saturated deadline, dismissal, frame consumption, wire encoding and wake selection in K. Rust lends storage for typed history, strings, accessories and pending payloads. The existing door_latest uses an arena that the Wasm backend cannot emit. kb_session specializes one latest-value slot. Synthetic tests cover queued dismissals because the real operation requests no resources.
- Auth-session validates URLs, grants, state and redirects in K and controls single-flight identity, retry, HTTP status, cancellation and release. The local-server port was absent at the last merge. au_loopback, au_http and au_retry supply the package-specific decisions. Rust performs listener I/O and calls the sheet. No browser, live identity provider or Swift runtime ran. Equal-length states are scanned in full. The tests give no machine-level timing guarantee.
- Open Rust trait callbacks, generic serialization and retained typed borrows have no equivalent on this K boundary. K issues tagged requests, edits caller-supplied slices and supplies concrete wire data. The adapters retain generic serde derives, Rust enum and JSON conversions, storage allocation, handle access, debug detail and some effect coordination. These obligations block full source ownership. BLOCKERS.md gives the failing probes and desired capabilities.

All 426 vendored files matched their sources byte for byte. The packages carry the available door, doubles and schema snapshots. Local-auth also carries secrets. The Rust consumers require the typed Rust dependencies during integration. Their K snapshots are vendored for future use. The authentication builds use base 004 text, radix and the JSON string writer. Keyboard writes two unsigned decimal fields with kb_number. No shared type was forked.

## Failures encountered and dispositions

- The early archive and Wasm probes printed `ar: error: unknown option -` and `clang: error: unable to execute command: posix_spawn failed: No such file or directory`. The runner supplies the archive filename and a scratch link to the bundled Wasm linker.
- The first zero-site parser raised `AttributeError: 'NoneType' object has no attribute 'groups'`. The driver handles the compiler's no-sites output. Direct linking produced `error[E0464]: multiple candidates for rlib dependency serde_json found`. The locked Cargo example now resolves dependencies. A keyboard comparison raised `AssertionError` when warnings entered stdout. Diagnostics now remain separate.
- Local-auth integration printed `error[E0308]: mismatched types` with `expected (), found Vec<HandleId>`. The adapter discards the list of released handles.
- Auth-session passed 110/114 in the first expanded replay. Pilot reported `slice.eq_at(0, len=16) out of bounds (slice len=2)`. Prefix checks now guard lengths. LSR1003 on tail_mut required both arguments to declare edit explicitly. LEAN_CUTPOINT_FAIL in test_au_tags stopped the first schema scan with `kmutate: the command does not pass on the unchanged copy`. Splitting the assertions into smaller groups kept all comparisons.
- Initial samples reported 5, 9 and 9 survivors in local-auth lib, native and schema. Keyboard had 8, 16 and 38. Auth-session had 5 and 9 before the schema failure. Added probes cover operation phases, vocabulary, scenario order, malformed backing, exact output bounds and error propagation. Later survivors exposed decimal powers, duplicate insertion and clipped callback, state and reply buffers. All remaining sampled changes are accounted for above.
- Early wait4 results included the launcher memory peak. The new Linux measurements read VmHWM in each process. An interim evidence audit read the previous auth-session evidence before the final check had written its digest and raised `KeyError: 'binary_sha256'`. The final audit checks all three refreshed records.

## Paired baselines

Each workload used an optimized Cargo host-dev build, one warmup pair and seven alternating pairs. Checksums agreed throughout. Time includes the K adapter. RSS includes process startup and libraries. These shared-machine medians describe the run only.

Workload | Rust ns | K ns | Rust peak KiB | K peak KiB
---|---:|---:|---:|---:
500,000 capability evaluations | 4,588,297 | 6,215,778 | 2,428 | 2,508
4,096 frames with 32 pushes each | 1,078,778 | 1,720,244 | 2,428 | 2,436
10,000 redirect verifications | 9,164,172 | 13,521,916 | 2,444 | 2,528

## Handoff

The next ownership step needs portable storage with scoped typed borrows, callback support and a boundary for generic Rust serialization. Replace the keyboard specialization when the arena implementation works on Wasm. Check the local-server interface when its K snapshot lands. Run the Swift driver on a macOS host. No shipping change or independent review is claimed.

The repository check passed all 22 budget tests, issue formatting and 1,374 references with zero unchecked or in error. The final audit matched the compiler digest, source hashes, test inputs, coverage rows, line counts and benchmark checksums.
