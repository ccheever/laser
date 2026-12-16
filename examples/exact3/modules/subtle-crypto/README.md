# Subtle crypto

Experimental arithmetic for comparison only. No side-channel or production security claim.

| Rust item | K interface | Owner |
|---|---|---|
| HashAlg | sc_size | K selects SHA-256, SHA-384 or SHA-512 |
| CryptoError, Display, Error | sc_error and status codes | K chooses the error and message. The caller owns the resulting text. |
| aes_gcm_encrypt, aes_gcm_decrypt | sc_gcm | K owns key expansion, counter mode, GHASH, authentication and release of plaintext |
| hmac_sign, hmac_verify | sc_hmac, sc_verify | K owns SHA-2 state, padding, tag and comparison |
| hkdf_derive_bits, pbkdf2_derive_bits | sc_derive | K checks lengths and iteration counts, derives and copies blocks |
| Ed25519SeedKeyPair, generate, from_seed, public_key_bytes, sign, Debug | sc_seed, sc_ed_sign, sc_pair_new, sc_pair_public, sc_pair_sign, sc_pair_debug | OS supplies random bytes. K derives and signs. Caller retains the opaque seed and public bytes. |
| ed25519_verify | sc_ed_verify | K checks lengths and the Edwards equation |
| ecdsa_p256_sign, ecdsa_p256_verify | sc_p_sign, sc_p_verify | K owns deterministic signing, SEC1 decoding, point and scalar arithmetic |
| RsaVerifyScheme, rsa_verify_der | sc_rsa | K decodes DER and verifies SHA-256 PSS or PKCS1 v1.5 |

K implements all listed arithmetic. Never use these variable-time routines with production secrets. The Unix host adapter gets 32 random bytes through getentropy, transports fixed-size keys and errors, and lends result storage. No ring or p256 call is made by the adapter. The original test still uses p256 to supply its independent public key. Failed authentication leaves the output unchanged. Other statuses authorize publication only on zero. A short loan (99) can be retried with larger storage. Drop local work on a trap. K uses fixed local scratch and never keeps a view after return.

The paired API owns the layout of the opaque 64-byte key loan. The Rust wrapper returns the borrowed span selected by K. Public-key formatting exposes only the length. A KDF length is passed as u64 and checked against the algorithm limits and output loan before any conversion to u32. A single-loan call refuses requests beyond its loan.

The full check compares all tag bytes and lengths 0 through 67 against the Rust SEC1 transcript in oracle/sec1.txt. For longer GCM messages, start sc_gcm_part with three zero words, repeat the key, IV and AAD, and pass nonempty block-aligned chunks followed by one final call. The last input for opening includes the tag. Keep all resulting bytes private until final success. On any error discard the state and all chunks. For PBKDF2 use sc_derive_at with digest-aligned byte offsets up to sc_pb_limit. The adapter uses 786432-byte windows and allocates the result once. Other individual inputs must fit one u32-length slice.

## Audit checks

Keep the repository's examples/exact3/base/snapshot directory available. Every mode reports matching snapshots for each vendored base file and requires the newest one. This revision uses 007.

The full run compares AES-GCM in both directions, HMAC signing and verification, HKDF, PBKDF2, Ed25519 verification, P-256 signing and verification, and RSA DER verification against the original Rust crate. The generator in oracle/differential.rs takes seed 7315309 and runs one million cases per listed operation. On a mismatch the assertion reports the case and input. Public-key cases mix malformed lengths and tags with sparse valid inputs. The counts include refusals. They do not represent a million successful signature operations. Fixed-size seed construction and Ed25519 signing use the separate vectors.

The unmodified crate tests and registry tests run with the K adapter. A separate test build runs each operation twice, changing one successful K return on the second run. The 16 probes in oracle/adapter/calls.rs require a change in the public answer or effect and must each fail on plain Rust for a missing call. Another scratch copy of Rust calls sc_verify inside hmac_verify and throws the answer away. The full check requires calls::verify to fail specifically for ignoring that answer. See rung3.result_dependencies, rust_bypass_refused and discard_refused in evidence.json.

The comparison example repeats eligible cases every 257 iterations. It must observe both the named K call and a changed public answer. An additional scratch build returns the original Rust result on a subset of inputs and must fail at the named watch. See rung3.differential.generated_dependencies and fallback_refused. Fixed mutation digests and failing test names align by index with rung2.refused. The raw watched binding digest includes the build path. The normalized digest substitutes $SOURCE for that path.

## Reproduction

Set LASER to the compiler, LASER_LEAN_CHECK to its checker and LASER_CACHE_DIR and CARGO_TARGET_DIR to writable build directories. Set RUST_TREE to the pinned Exact3 checkout and RUSTUP_TOOLCHAIN to 1.100.1. Set K_PIN or LASER_PIN to the compiler commit. The full run records this value, the SHA-256 of the executable and the output of rustc --version. For a Rust archive without Git metadata, set EXACT3_PIN. Use a native C toolchain, Python 3.9 or newer, Node and the cached locked Cargo dependencies.

From this directory run the following commands.

```sh
./check.sh
env -u RUST_TREE ./check.sh k
./check.sh bench
```

The first command regenerates the Rust vectors and compares their bytes to oracle/vectors.txt. It joins K files in oracle/order, runs the three test builds with oracle/limits.lsrk, verifies native64 and wasm32 with Lean, builds the static library, executes Wasm and runs the Rust integrations. Each laser test invocation checks that its one joined input completed and every test ran. Only a reported test failure can reject a fixed mutation. The K-only command uses committed inputs and skips Cargo, Rust and fault seeding. The bench command warms both arms, checks their outputs and alternates seven pairs of release runs. The workload is AES-256-GCM sealing of the registry payload.

All outputs, including vectors.txt, evidence.json and baseline.json, go under `$CARGO_TARGET_DIR/module-audit/subtle-crypto/`. Committed evidence and oracle/baseline.json are snapshots. Rust tests run in a private workspace. Its Cargo.lock is pruned with offline cargo tree and checked against the source lock before offline locked builds. Only the selected package is overlaid. The registry uses all three as dev dependencies. Supplemental adapter tests run separately after the unmodified suites.

The per-file results in mutation-sweep.tsv retain each original compiler pin and source digest. Explanations in mutation-survivors.tsv include historical cases. Run a new sweep only for changed inputs, with at most 40 faults and two jobs. Use the smallest affected K vector replay as the fast stage. The full K vector replay is `python3 -B oracle/mutate.py`.

The crypto mutation driver splits the joined declarations by algorithm, compiles each group with its transitive dependencies and reuses byte-identical builds. Every invocation executes all test exports. The main check builds the entire joined program.

## Scaffolding

The Rust vector and comparison harnesses use 867 lines, the benchmark 14, the adapter 325 and its supplemental tests 184. The three Python drivers use 530 lines, the Node runner 15 and the supplemental K tests 437. Generated ABI bindings stay in the build directory.
