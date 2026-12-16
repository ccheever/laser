# Built-ins parity

| Rust item | K interface | Owner |
|---|---|---|
| OpenUrlError, dispatch_open_url | bi_open, bi_complete | K parses, normalizes, checks grants and maps dispatch completion. The host provides the one-shot callback and its error string. |
| WakeLockBackend | bi_backend, bi_parse_backend | K tags 0..4 in declaration order and kebab-case names |
| WakeLockSession, new, backend, is_os_lock_active, acquire, release, destroy | bi_wake, bi_grow, bi_exhausted, bi_rehash | K initializes the session and owns its backend, active count, destruction flag, sequence and live tokens. The caller retains opaque storage across calls. |
| SharePayload, ShareError, validate_share_payload | bi_share, bi_pack, bi_unpack, bi_field_name, bi_field_index, bi_field_step | K selects field names, tracks duplicate fields and checks presence, URL and signature in order. Input strings and bytes belong to the caller. |

The Rust adapter lends buffers to synchronous calls and projects the Rust record and enum traits. K consumes explicit nullable URL and PNG bits. A successful gate authorizes one callback with the original URL. Discard scratch on error. Wake op 0 initializes four header words, 1 and 2 query backend and activity, 3 acquires, 4 releases and 5 destroys. A zero acquisition allows retry only when bi_grow requests more space. The host releases the backing loan at drop.

K rehashes live tokens into a larger loan before retrying acquisition. Release uses backward shift deletion. Lend at least the wire length to bi_unpack to cover deeply nested skipped values.

The K wire codec uses the Serde JSON field order and byte array representation. bi_pack and bi_unpack take title, text, URL and PNG presence bits 4, 8, 1 and 2 respectively. Decoding publishes four span pairs only on success. Discard the prefix on refusal. The adapter exposes Serde traits for generic Rust callers as a projection of these public data types.

An exhausted sequence has a separate K status. The checked Rust adapter panics on overflow. A destroyed session still returns None. A new session can reuse storage only after initialization.

SharePayload and WakeLockBackend use Rust Serde visitors. K supplies names and maps identifiers. The K lookup takes bi_backend or bi_field_name as a function parameter. The public map visitor also uses the duplicate check from bi_unpack. Generic trait calls, value construction and Serde diagnostics remain Rust. The host supplies an arbitrary FnOnce closure, which can capture runtime state. The full check also compares both adapter and Rust transcripts with oracle/wake.txt.

## Audit checks

Keep the repository's examples/exact3/base/snapshot directory available. Every mode reports matching snapshots for each vendored base file and requires the newest one. This revision uses 007.

The full run compares dispatch, share validation, wake transitions, backend JSON and share JSON against the original Rust crate. The generator in oracle/differential.rs takes seed 7315309 and runs one million cases per listed operation. On a mismatch the assertion reports the case and input. The auxiliary share codec compares acceptance and canonical bytes. The public payload and backend comparisons include error text.

The unmodified crate tests and registry tests run with the K adapter. A separate test build runs each operation twice, changing one successful K return on the second run. The 11 probes in oracle/adapter/calls.rs require a change in the public answer or effect and must each fail on plain Rust for a missing call. Another scratch copy of Rust calls bi_share inside validate_share_payload and throws the answer away. The full check requires calls::share to fail specifically for ignoring that answer. See rung3.result_dependencies, rust_bypass_refused and discard_refused in evidence.json.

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

For a mutation sweep run the following loop. The replay command uses the files in each copy created by kmutate. The rows of mutation-sweep.tsv record the compiler, source digest and counts for the last sweep of each file. The explanations in mutation-survivors.tsv include earlier revisions.

```sh
for file in *.lsrk vendor/*/*.lsrk
do
  count=40
  case "$file" in vendor/*) count=10 ;; esac
  kmutate "$file" --root . --max "$count" --run 'python3 -B oracle/mutate.py'
done
```

## Scaffolding

The Rust vector and comparison harnesses use 422 lines, the benchmark 23, the adapter 327 and its supplemental tests 129. The three Python drivers use 418 lines, the Node runner 11 and the supplemental K tests 178. Generated ABI bindings stay in the build directory.
