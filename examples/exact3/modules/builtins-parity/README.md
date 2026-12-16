# Built-ins parity

| Rust item | K interface | Owner |
|---|---|---|
| OpenUrlError, dispatch_open_url | bi_scheme, bi_grant, bi_complete, bi_open | K parses, normalizes, checks grants and maps dispatch completion. The host provides the one-shot callback and its error string. |
| WakeLockBackend | bi_backend, bi_parse_backend, bi_variant, bi_expected | K tags 0..4 in declaration order and kebab-case names |
| WakeLockSession, new, backend, is_os_lock_active, acquire, release, destroy | bi_wake, bi_active, bi_acquire, bi_plan, bi_retry, bi_route, bi_retire, bi_drop_pages | K initializes the session and owns its backend, active count, destruction flag, sequence and live tokens. The caller retains opaque storage across calls. |
| SharePayload, ShareError, validate_share_payload | bi_share, bi_pack, bi_unpack, bi_field_name, bi_field_index, bi_field_step, bi_transfer, bi_expected, bi_text_window | K selects field names, tracks duplicate fields and checks presence, URL and signature in order. Input strings and bytes belong to the caller. |

The host lends memory, invokes the supplied FnOnce and calls the caller's Serde traits. For dispatch, feed bi_scheme 4,096-byte windows until it rejects or returns the length of the last scheme fragment. Earlier fragments have at least 16 bytes. Compare one grant at a time through bi_grant, including the remaining lengths as u64. Only a successful grant authorizes a host call with the original URL. Feed completion to bi_complete. Discard scratch on error. The contiguous bi_open interface remains available for K callers and vectors.

A wake session starts with a four-word K header and a one-word empty directory. K selects storage requests, table growth, rehashing, token order, lookup, backward-shift deletion and release. On growth bi_plan requests either more directory words, a rehash or a new page. A sealed page accepts releases only. Its largest issued token and physical loan slot are stored in K's sorted directory. bi_route does a binary search. bi_retire requests release of an empty page and updates the slot of the last loan before it moves. On destroy, clear the directory and release the sealed loans. Drop all loans at session end. The host keeps only the current loan, opaque backing allocations and the directory loan. Every production page is at most 2^30 words. A 64-bit address space holds fewer than 2^31 full pages, so a count and two words per sealed page fit a u32-length directory.

The share validator receives the first 32 bytes of each field, enough to include every inspected prefix. K discards any trailing partial UTF-8 scalar in that window. For full JSON decoding lend at least the wire length to bi_unpack for skipped values.

The K wire codec uses the Serde JSON field order and byte array representation. bi_pack and bi_unpack take title, text, URL and PNG presence bits 4, 8, 1 and 2 respectively. Decoding publishes four span pairs only on success. Discard the prefix on refusal. The adapter exposes Serde traits for generic Rust callers as a projection of these public data types.

An exhausted sequence has a separate K status. The checked Rust adapter panics on overflow. A destroyed session still returns None. A new session can reuse storage only after initialization.

K chooses numeric and string identifiers, field order, duplicate handling and the expected text supplied to Serde. The host converts typed values and uses the static field and variant tokens required by the Rust trait. The runtime tests compare those tokens against K. Neither trait uses a derive or a label cache. In the generic interface the caller's serializer or deserializer is responsible for its wire format and concrete error objects.

## Audit checks

Keep the repository's examples/exact3/base/snapshot directory available. Every mode reports matching snapshots for each vendored base file and requires the newest one. This revision uses 007.

The full run compares dispatch, share validation, wake transitions, backend JSON and share JSON against the original Rust crate. The generator in oracle/differential.rs takes seed 7315309 and runs one million cases per listed operation. On a mismatch the assertion reports the case and input. The wake comparison runs each input against ordinary K allocation sizes and against a 2,048-word page size, counting the input once. Additional dispatch cases cross the 4,096-byte boundary. The auxiliary share codec compares acceptance and canonical bytes. The public payload and backend comparisons include error text.

The unmodified crate tests and registry tests run with the K adapter. A separate test build runs each operation twice, changing one successful K return on the second run. The 20 probes in oracle/adapter/calls.rs require a change in the public answer or effect and must each fail on plain Rust for a missing call. Another scratch copy of Rust calls bi_share inside validate_share_payload and throws the answer away. The full check requires calls::share to fail specifically for ignoring that answer. See rung3.result_dependencies, rust_bypass_refused and discard_refused in evidence.json.

The comparison example repeats eligible cases every 257 iterations. It must observe both the named K call and a changed public answer. An additional scratch build returns the original Rust result on a subset of inputs and must fail at the named watch. See rung3.differential.generated_dependencies and fallback_refused. Fixed mutation digests and failing test names align by index with rung2.refused. The raw watched binding digest includes the build path. The normalized digest substitutes $SOURCE for that path.

## Reproduction

Set LASER to the compiler, LASER_LEAN_CHECK to its checker and LASER_CACHE_DIR and CARGO_TARGET_DIR to writable build directories. Set RUST_TREE to the pinned Exact3 checkout and RUSTUP_TOOLCHAIN to 1.100.1. Set K_PIN or LASER_PIN to the compiler commit. The full run records this value, the SHA-256 of the executable and the output of rustc --version. For a Rust archive without Git metadata, set EXACT3_PIN. Use a native C toolchain, Python 3.9 or newer, Node and the cached locked Cargo dependencies.

From this directory run the following commands.

```sh
./check.sh
env -u RUST_TREE ./check.sh k
./check.sh bench
```

The first command regenerates the Rust vectors and compares their bytes to oracle/vectors.txt. It joins K files in oracle/order, runs the three test builds with oracle/limits.lsrk, verifies native64 and wasm32 with Lean, builds the static library, executes Wasm and runs the Rust integrations. Each laser test invocation checks that its one joined input completed and every test ran. Only a reported test failure can reject a fixed mutation. The K-only command uses committed inputs and skips Cargo, Rust and fault seeding. The bench command warms both arms, checks their outputs and alternates seven pairs of release runs. The workload is share validation of a PNG and HTTPS link.

All outputs, including vectors.txt, evidence.json and baseline.json, go under `$CARGO_TARGET_DIR/module-audit/builtins-parity/`. Committed evidence and oracle/baseline.json are snapshots. Rust tests run in a private workspace. Its Cargo.lock is pruned with offline cargo tree and checked against the source lock before offline locked builds. Only the selected package is overlaid. The registry uses all three as dev dependencies. Supplemental adapter tests run separately after the unmodified suites.

The per-file results in mutation-sweep.tsv retain each original compiler pin and source digest. Explanations in mutation-survivors.tsv include historical cases. Run a new sweep only for changed inputs, with at most 40 faults and two jobs. Use the smallest affected K vector replay as the fast stage. The full K vector replay is `python3 -B oracle/mutate.py`.

## Scaffolding

The Rust vector and comparison harnesses use 517 lines, the benchmark 23, the adapter 396 and its supplemental tests 341. The three Python drivers use 488 lines, the Node runner 11 and the supplemental K tests 308. Generated ABI bindings stay in the build directory.
