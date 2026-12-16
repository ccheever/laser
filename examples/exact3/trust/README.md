# exact-trust in Laser K

This zero-I/O port leaves the clock, network, durable storage and atomic persistence with the caller. K owns temporary storage, validation, signature work and publication decisions. The reference and test signing keys live only in the oracle. Fixed-width u32 indices address borrowed bytes. Times, byte totals and versions use u64. A trap discards unpublished work.

| Rust public item | K counterpart and ownership |
| --- | --- |
| ROOT_LIMIT, TARGETS_LIMIT, TIMESTAMP_LIMIT | TRUST_ prefixed K byte limits |
| MAX_ROLE_KEYS, MAX_SIGS_PER_ROLE, MAX_ROOT_STEPS | TRUST_ prefixed K capacity limits |
| CLOCK_SKEW_SECS, DEFAULT_AUTOMATED_MAX_AGE, DEFAULT_SIGNED_HEAD_MAX_AGE, MAX_SIGNED_HEAD_AGE | TRUST_ prefixed K time constants |
| Ed25519Verifier::verify, RingEd25519Verifier | trust_ed25519 and parted trust_ed25519_part/last directly, or trust_candidate requests a caller-provided verifier. The adapter's default verifier calls K. |
| key_id, sha256_bytes, sha256_hex | trust_key_id, trust_sha256_bytes, trust_sha256_hex, and parted trust_sha256_part/last; K writes caller buffers |
| valid_origin_url | trust_valid_origin_url and parted trust_path_part; K validates all bytes including >= 4 GiB URLs |
| Envelope, SignatureEntry | K payload range and ordered signature entries, preserving copies and borrowing input for the call |
| FreshnessPolicy (Automated, SignedHead) | K mode and max_age_secs from root |
| RoleKeys, PublicKeyEntry | K threshold, count and ordered key ID / public key entries |
| RootMetadata | K domain, channel, version, issued_at, expires_at, freshness, max_targets_validity and three roles |
| TargetsMetadata | K domain, channel, sequence, issued_at, expires_at, target, commit, manifest hash and size, optional core and qualification hashes |
| TimestampMetadata | K domain, channel, timestamp_seq, issued_at, expires_at, targets_sequence and targets_sha256 |
| parse_envelope, parse_root, parse_targets, parse_timestamp | trust_parse_envelope, trust_parse_root, trust_parse_targets, trust_parse_timestamp. K validates and indexes fields. |
| encode_envelope, serialize_root, serialize_targets, serialize_timestamp | trust_encode_envelope or trust_encode_rows, trust_serialize_root, trust_serialize_targets, trust_serialize_timestamp. K emits canonical bytes. |
| TrustState | K snapshot with domain, channel, root version and bytes, both sequence floors and pins, optional epoch keys and time floor. Caller persists it. |
| TrustError (all variants), Display, Error | K status, role, detail and variant arguments. Diagnostic presentation belongs to caller. |
| VerifierPolicy, Default | K per-role check cap, default MAX_SIGS_PER_ROLE |
| VerificationCounts, Default | K counters for root steps, root checks and total checks, initially zero |
| VerifiedRoot | K authenticated snapshot, root, rotated flag and counts |
| VerifiedOutcome | K next snapshot, root, targets, targets hash, counts and warnings |
| UpdateError, Display, Error | K error plus optional authenticated prefix. Caller persists that prefix even on failure. |
| verify_root_self_signature | trust_dispatch mode 0, K bootstrap checks |
| verify_root_chain | trust_dispatch mode 1 and trust_chain, K publishes only authenticated steps |
| verify_release | trust_dispatch mode 2 and trust_release, K stages release and publishes only on success |
| verify_update | trust_dispatch mode 3, K composes both stages preserving rotations |

## Running the gate

From this directory on the lane Mac, use the pinned environment with the offline Cargo cache populated. The lane fetched the missing pinned ibex3 dependency once into scratch/cargo-home. The reference workspace isolates the two crates and checks the retained lock entries against the pin. Integration uses an independent copy of the full locked workspace.

```bash
source /Users/ccheever/k-port/lanes/crypto/lane-env.sh
bash check.sh
bash check.sh bench
```

`check.sh` records each successful stage in evidence.json. The Rust harvester runs the explorer assertions and records inputs and answers, including the ordered verifier requests, against the unmodified crate. It compares the capture with oracle/vectors.gz before generating tests. Identical primitive calls share a test. Each policy invocation consumes its entire ordered transcript in K and checks its result and published bytes. Native comparisons additionally run the integrated K cryptography path and request every verifier tuple individually. Wasm runs the generated replay tests under Node.

The adapter presents the pinned public data declarations, Rust error formatting and a conversion between those structures and K storage. Rust owns the returned Rust containers. K decides all protocol results and owns all verification work under the default verifier. The supplied trait may observe calls or implement its own verification. The store, caller-provided clock and test signing stay outside this crate. No durable write is performed here.

## Interface storage

`trust_parse` accepts role 0 (custom envelope), 1 (root), 2 (targets) or 3 (timestamp). On success it publishes 32 u64 slots and 3,168 bytes. On failure it returns the error code with the output unchanged. The caller supplies the custom role name and limit. All text ranges point into the original input.

| Slots | Meaning |
| --- | --- |
| 0–2 | role, payload length, signature count |
| 3–6 | domain and channel offset/length pairs |
| 7–9 | version or sequence, issued_at and expires_at |
| 10–12 | freshness tag (1 automated, 2 signed head), age, max_targets_validity |
| 13–18 | threshold/count pairs for root, targets and timestamp |
| 19–22 | target and commit offset/length pairs |
| 23–25 | manifest_bytes or targets_sequence, presence of core and qualification hashes |
| 26–31 | private scratch, cleared on parse success |

Bytes 0–95 contain the primary and optional hashes. At 96, 608 and 1120 are eight slots per role, each a binary 32-byte ID and 32-byte public key. At 1632 are up to sixteen ID and signature pairs of 96 bytes each. Writers return a UTF-8 prefix length. Zero rejects the output, including any partial prefix. For writing arbitrary Rust key labels, set slot 30 to 1 and slots 26–28 to list offsets in the variable byte bank. Each row starts with a little-endian u32 label length followed by the UTF-8 label and public key. trust_encode_rows accepts the same format with signatures in place of public keys.

`trust_dispatch` takes the immutable request packed by `oracle/packet.rs`. The first 36 little-endian u64 words contain the three versions or floors, time floor, timestamp pin flag, epoch count (`u64::MAX` means `None`, arbitrary caller-supplied counts and arbitrary UTF-8 epoch IDs are supported), five lengths for domain, channel, root, timestamp and targets, chain count, clock flag, clock, cap, timestamp flag, 16 chain lengths, three prior counts and mode. Mode 2 consumes the serialized metadata of `VerifiedRoot.root` directly, matching Rust even on caller-edited `VerifiedRoot` structs or empty `root_bytes`, and handles `total_sig_checks` overflow identically to Rust. A mode 2 request carries no root chain, as `verify_release` takes none: a nonzero chain count is refused with 99.

The caller supplies 17 u64 reply words and 16,480 output bytes. The first five words hold status, role and up to three error arguments. oracle/parse.rs lists exact detail strings and oracle/adapter/lib.rs maps all status fields. Slots 5–11 carry rotation, root version, timestamp floor, targets floor, time floor, timestamp pin flag and epoch count. Slots 12–16 carry the three counts, warning count and root byte length. State bytes use the same 1,088-byte prefix followed by the selected root. Domain and channel stay unchanged. Mismatch bytes start at 9280. Published metadata is recoverable through trust_parse on the selected root and original targets.

Empty answers select direct K verification. For the verifier trait, start with byte 1. Status 98 requests a signature check using the first 32 output bytes as key, the next 64 as signature and reply word 2 bytes of payload after that. Append one verdict byte and that entire tuple to the answers and retry the same immutable call. K rechecks the transcript before consuming it. Once a request passes the clock, time floor and root step count checks (errors 45, 46 and 48), answers left over after the last call K needs are refused with 99. Discard the transcript on cancellation. Never accept answers from the network. Status 99 means invalid ABI input and leaves no publishable result. On ordinary error persist only a flagged rotated prefix. On chain success persist before verifying a release. Release success publishes both pins and floors together.

## Scaffolding and limits

Run `sh check.sh` (or `sh check.sh bench`) in POSIX `sh` from this directory with `LASER`, `LASER_LEAN_CHECK`, and `EXACT3_BASE` (or `RUST_TREE`) set (e.g. `. ~/k-port/env.sh`). No lane-specific paths are embedded. The crate gate reuses `../data/crypto/oracle/` for environment, standard library join, reference build, evidence, Wasm, and paired timing helpers. Generated bindings, the Rust harness, test fixtures, and the adapter are outside the port total.

The replay runs 1,353 vector operations (920 three-arm tests, 918 Wasm tests) and refuses 52 targeted mutations in `oracle/mutate.sh`. The differential driver compares 1,001,620 origins, 4,645 `ring` edge vectors, 1,000,000 generated Ed25519 tuples, 1,620 parser cases, 205 direct/trait calls (516 ordered verifier requests), and parted `2^32+77` byte SHA-256 and Ed25519 inputs against Rust. The full integration pass runs the six original explorer tests, 109 `exact-delivery` tests (1 upstream ignore for `seeded_delivery_behavior`), 143 public state probes, `2^32+77` byte public checks, and 1,000,000 generated metadata sets. The K Ed25519 implementation is experimental, variable-time, and limited to verification of public inputs. It has no independent security review.
