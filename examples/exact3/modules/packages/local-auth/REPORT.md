# Local authentication, keyboard and authentication sessions

All nine files reached rung 3 on Laser Update 5. K owns the native state transitions, results, failures and effect requests. Three libraries still expose generic Rust serde implementations. Each package README maps the public interface and counts the scaffolding separately.

## Highest evidenced rung

Rung | Files | Rust lines | Status
---|---:|---:|---
1 | 0 | 0 | All builds advanced to replay
2 | 0 | 0 | All replays advanced to integration
3 | 9 | 3,652 | 3 complete native files (728), 3 partial libraries (1,380), 3 replayed test files (1,544)
4 | 0 | 0 | Reserved for independent review

Package | Rust lines | Lean approved / residual | Rust vectors | Cases per build | Targeted refused | Sample refused | Skips detected | Package tests passed
---|---:|---:|---:|---:|---:|---:|---:|---:
local-auth | 1,018 | 154 / 90 | 68 | 80 | 21 | 120 / 120 | 15 | 3
keyboard | 1,019 | 56 / 67 | 38 | 49 | 19 | 120 / 120 | 11 | 8
auth-session | 1,615 | 316 / 273 | 137 | 156 | 40 | 119 / 120 | 19 | 8
Total | 3,652 | 526 / 430 | 243 | 285 | 80 | 359 / 360 | 45 | 19

## Reproduction and limits

Use the lane environment with RUST_TREE pointing to the pinned Exact3 checkout. From each package run `./check.sh` followed by `./check.sh bench`. Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f used rustc 1.100.1 (20ddd0171 2026-11-25). Laser 91ed8193ec878057442a32463ff2c33e4a7b57be supersedes the requested Update 4. The executable SHA-256 was 9bc384f305194eb9f1ecc2b53f4e74bc13a61d9f880b0e601979dbcca1e622cd. Each evidence.json includes the host, joined K digest, commands, counts and compiler revisions.

K builds independently of the Rust tree. The original and adapted Rust harvests both match the committed vectors including descriptors. The remaining 42 cases exercise private state, ordering, capacities and refusals. Native release, forced ASan/UBSan, Pilot and Wasm with Node each passed 285 cases. Lean residuals retain runtime checks. The joined sources were checked for unresolved and duplicate names, unsafe byte comparisons, float arithmetic, signed slices and large Wasm locals. No published silent finding named these packages.

The optimized Rust comparisons ran one million inputs per category across 4 local-auth, 2 keyboard and 10 auth-session categories. They share generated inputs within each package. Two additional runs each covered all 1,112,064 Unicode scalars for whitespace classification and string escaping respectively. The auth-session table is committed as K and was checked against the pinned formatter. Inputs, seeds and limitations are described in each research.md.

The unchanged Cargo baseline passed 60 tests with 23 ignored. In each scratch integration the driver substitutes one package, checks original test bytes and runs those tests and exact-module-registry. Each of the three registry runs passed the same 41 cases with 23 ignored. Simultaneous substitution was outside these runs. A separate audit executable returns early before each generated package binding in turn. A failure counts only with that binding's skip diagnostic. The synchronous probes avoid blocking on a skipped loopback call. Ordinary integration includes local TCP. Linux excludes the ignored macOS Swift driver. Its URL literals are replayed separately. No biometric dialog, browser or live identity provider ran.

The mutation runner executes `./check.sh replay` in an isolated copy of the K build inputs with the committed vectors and private tests. Each of nine implementation files was sampled with kmutate seed 1, up to 40 edits and a 120-second timeout per edit. One sampled change was equivalent. In auth-session/schema.lsrk line 72, testing n <= 0 has the same effect as testing n < 0. base_quote returns a negative error or at least two bytes including the quotes. The exact edit is recorded in auth-session/mutation-survivors.tsv. No mutation reached the outer timeout on the final runs. Unsampled edits remain a source of uncertainty.

## Ownership and remaining capability

- Local-auth selects foreground and gesture checks, prompt, counter update, store actions, error priority and teardown. The host supplies the evaluator, scoped store and door. Tests use an in-memory store.
- Keyboard runs door_latest in a local arena, tracks the pending observation and deadline by index, and controls publication, queue order, slot moves and destruction. Rust lends storage for typed payloads, strings and JSON views. The real dismissal has no resources, so queued and duplicate wakes also have synthetic coverage.
- Auth-session validates grants and redirects, drives listener retry and cancellation, selects sheet actions, writes errors and publishes borrowed result boundaries. The host supplies socket and sheet calls. The loopback address uses the vendored local-server writer. Equal-length state comparisons make no machine timing guarantee.
- The public serializer and deserializer are generic over a caller's Rust trait implementation, associated errors and borrowing lifetime. This holds back declarations spanning 22/406 lines of local-auth, 16/291 of keyboard and 14/683 of auth-session. Each lib.rs stays partial. BLOCKERS.md lists the types and diagnostics from each repro/serde.lsrk. Finishing requires a typed generic trait boundary. The host projections and backing remain visible in each adapter.

All 787 vendored K files matched the merged dependency or base snapshot content, including 93 copies from base 006. The build uses the needed declarations from the unchanged dependencies. The adapters still call the original typed Rust dependencies.

## Paired baselines

The workloads are 500,000 capability evaluations, 4,096 frames of 32 keyboard pushes and 10,000 redirect verifications. Each uses optimized Cargo host-dev builds, one warmup and seven alternating measured pairs with matching checksums. Values are medians. K includes the adapter. Linux VmHWM includes process startup and libraries. Shared-machine contention affects these observations. Raw samples are in baseline.json.

Package | Rust ns | K ns | K / Rust | Rust peak KiB | K peak KiB
---|---:|---:|---:|---:|---:
local-auth | 2,044,436 | 3,459,207 | 1.69 | 2,428 | 2,572
keyboard | 793,813 | 1,129,324 | 1.42 | 2,428 | 2,432
auth-session | 3,390,238 | 4,665,416 | 1.38 | 2,444 | 2,588

## Failures encountered and dispositions

- The early archive and Wasm probes printed `ar: error: unknown option -` and `clang: error: unable to execute command: posix_spawn failed: No such file or directory`. The runner supplies the archive filename and a scratch link to the bundled Wasm linker.
- The first zero-site parser raised `AttributeError: 'NoneType' object has no attribute 'groups'`. The driver handles the compiler's no-sites output. Direct linking produced `error[E0464]: multiple candidates for rlib dependency serde_json found`. The locked Cargo example now resolves dependencies. A keyboard comparison raised `AssertionError` when warnings entered stdout. Diagnostics now remain separate.
- Local-auth integration printed `error[E0308]: mismatched types` with `expected (), found Vec<HandleId>`. The adapter discards the list of released handles.
- Auth-session passed 110/114 in the first expanded replay. Pilot reported `slice.eq_at(0, len=16) out of bounds (slice len=2)`. Prefix checks now guard lengths. LSR1003 on tail_mut required both arguments to declare edit explicitly. LEAN_CUTPOINT_FAIL in test_au_tags stopped the first schema scan with `kmutate: the command does not pass on the unchanged copy`. Splitting the assertions into smaller groups kept all comparisons.
- Initial samples reported 5, 9 and 9 survivors in local-auth lib, native and schema. Keyboard had 8, 16 and 38. Auth-session had 5 and 9 before the schema failure. Added probes cover operation phases, vocabulary, scenario order, malformed backing, exact output bounds and error propagation. Later survivors exposed decimal powers, duplicate insertion and clipped callback, state and reply buffers. All remaining sampled changes are accounted for above.
- Early wait4 results included the launcher memory peak. The new Linux measurements read VmHWM in each process. An interim evidence audit read the previous auth-session evidence before the final check had written its digest and raised `KeyError: 'binary_sha256'`. The final audit checks all three refreshed records.
- Earlier Wasm arena builds reported `use of undeclared identifier 'LaserArena'`. Update 5 builds the real door transition. A preflight sample path collision printed `NotADirectoryError: [Errno 20] Not a directory`. The check now uses its own mutation-inputs directory.
- Keyboard first accepted four stream changes. A second run accepted a false-to-true change in the caller. Budget probes now force both allocation failures, verify failure propagation without losing pending state and require allocation-free destruction. Local-auth accepted a native initialization change from `phase==3` to `true`. Checks now require the initialization action and a cleared counter.
- The keyboard rerun rejected all 120 sampled edits, then raised `AssertionError` for the stale native.lsrk line 33 exception. The seed no longer selected that equality change after the implementation grew. The stale row was removed and the full check repeated.
- The first updated auth-session library run reported `40 seeded, 33 refused, 1 timed out, 6 SURVIVED`. Eight added Rust vectors cover malformed schemes, lookalike hosts, exact IPv6 prefix length and unknown reducer operations. Private tests exercise grant offsets and release on cancellation. A mutation suppressed advancement past an ampersand and looped forever. The Wasm runner now bounds the synchronous test loop to ten seconds after loading the module. This detects nontermination inside the outer build and replay timeout.
- The full branch whitespace check reports `auth-session/vendor/local-server/vendor/schema/fields.lsrk:172: new blank line at EOF.` This copy matches upstream byte for byte. The owned changes pass the whitespace check.

## Repository checks

The combined `npm run check` timed out twice (60.11 and 62.75 seconds). It printed `Gate exceeded its 60-second budget.` with ETIMEDOUT on caps tests, issues and LLP references. The four individual commands passed on both attempts. On the final run, `node scripts/caps.mjs` passed seven budget categories and `node scripts/caps.test.mjs` passed 22/22. `node scripts/issue.mjs check` passed. `python3 ref-check` covered 310 LLP documents and 2,089 references in 47,376 files, with no errors or unchecked references.
