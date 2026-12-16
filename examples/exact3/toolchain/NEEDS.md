# Types owned outside exact-toolchain

These requests concern stable K values that survive more than one operation.
The existing wire functions remain in use. Each count is the sum of the
listed production files. A file can wait for more than one type.

| Owner | Owned type | K interface needed | Waiting Rust paths | Lines |
|---|---|---|---|---:|
| exact-toolchain-api | Manifest, File and Part | Decode into owned ordered file and part rows. Return the exact validation error, including duplicate fields. Expose a lookup by component and file name. | `toolchain/src/cache.rs`, `toolchain/src/lib.rs`, `toolchain/src/main.rs`, `toolchain/src/parts.rs`, `toolchain/src/release.rs` | 1,933 |
| exact-toolchain-api | Target, ArtifactTarget and Component | Publish the existing tag parser, formatter and pack relation as typed operations. Refresh the Debug table against pinned Rust. | `toolchain/src/lib.rs`, `toolchain/src/main.rs`, `toolchain/src/parts.rs`, `toolchain/src/payload.rs`, `toolchain/src/release.rs` | 2,556 |
| exact-toolchain-api | Pack, Packed, Fetch and Installed | Create and edit pack and fetch jobs and encode the public results without a Rust map or path list. | `toolchain/src/lib.rs`, `toolchain/src/main.rs`, `toolchain/src/parts.rs`, `toolchain/src/update.rs` | 1,528 |
| exact-toolchain-api | ReleaseHead | Decode, validate and encode signed heads. Borrow the chain of digests and the commit name across callbacks. | `toolchain/src/catalog.rs`, `toolchain/src/ledger.rs`, `toolchain/src/publish.rs`, `toolchain/src/release.rs`, `toolchain/src/trust_bridge.rs`, `toolchain/src/trust_publish.rs`, `toolchain/src/trust_publish_floor.rs` | 6,387 |
| exact-toolchain-api | ReleaseReceipt | Expose a stable receipt row and exact JSON read and write operations. | `toolchain/src/release.rs`, `toolchain/src/update.rs` | 866 |
| exact-toolchain-api | CatalogReleasePin, CatalogReleaseStatus and CatalogPartPin | Build and enumerate ordered release and part pins for retained catalog pages. | `toolchain/src/catalog.rs` | 1,194 |
| exact-toolchain-api | Refusal | Publish code, reason and optional remedy as stable spans, preserving the public display and debug rules. | `toolchain/src/main.rs`, `toolchain/src/payload.rs`, `toolchain/src/publish.rs`, `toolchain/src/publish_main.rs`, `toolchain/src/release.rs`, `toolchain/src/update.rs` | 3,404 |
| exact-trust | TrustState | Create a retained K state from decoded bytes and lend its authenticated root, timestamp keys and floors through activation. | `toolchain/src/catalog.rs`, `toolchain/src/trust_bridge.rs`, `toolchain/src/trust_publish.rs`, `toolchain/src/trust_publish_origin.rs`, `toolchain/src/trust_state.rs` | 4,470 |
| exact-trust | RootMetadata, TargetsMetadata and SignatureEntry | Lend authenticated chain, key and signed target rows across a publication or catalog install. Include errors and partial progress. | `toolchain/src/catalog.rs`, `toolchain/src/trust_bridge.rs`, `toolchain/src/trust_publish.rs`, `toolchain/src/trust_publish_floor.rs`, `toolchain/src/trust_publish_origin.rs` | 5,826 |
| exact-trust | FreshnessPolicy, VerifierPolicy and VerifiedOutcome | Expose typed policy and result records and checkpoint transitions. Keep the current verifier callback contract. | `toolchain/src/catalog.rs`, `toolchain/src/publish.rs`, `toolchain/src/trust_bridge.rs`, `toolchain/src/trust_publish.rs`, `toolchain/src/trust_publish_floor.rs`, `toolchain/src/trust_publish_origin.rs` | 7,060 |
| exact-trust | Ed25519Verifier | Make the existing verification operations callable on borrowed K signature rows without constructing a Rust verifier object. | `toolchain/src/catalog.rs`, `toolchain/src/trust_publish.rs` | 2,681 |
| exact-filesystem | Directory | Lend the held directory identity, no-follow open and reparse completion to a K job. Expose a live NT driver. | `toolchain/src/cache_windows.rs`, `toolchain/src/local_windows.rs` | 272 |
| ring (signing service needed) | Ed25519KeyPair | Load PKCS#8 into an owner-held key slot. Lend its public bytes, sign a message into a 64-byte loan and release the slot. Preserve invalid-key errors. | `toolchain/src/catalog.rs`, `toolchain/src/publish.rs`, `toolchain/src/trust_ledger.rs`, `toolchain/src/trust_publish.rs` | 4,115 |
| rustls and ureq | ClientConfig and Agent | Lend a TLS configuration with the selected roots and return transport and certificate errors to the K HTTP driver. | `toolchain/src/http.rs` | 510 |
| flate2 | GzEncoder | Provide deterministic streaming gzip output and finish results over a K byte loan. | `toolchain/src/lib.rs` | 674 |
| tar | Archive and Entries | Expose a retained entry cursor with raw path, type, data and errors over K storage. | `toolchain/src/lib.rs` | 674 |

The vendored API already supplies tc_run and the target policy used by
payload. The trust snapshot supplies trust_parse, trust_ed25519, envelope
encoding and digest operations. The filesystem request protocol and
the grants Windows component validator are also available. The requests
above are for the remaining retained state and platform completions.
Raw OS descriptors remain host resources. The local XtcFileLease owns
their K slot and generation and does not redefine Directory.

The local modules/subtle-crypto port offers sc_pair_new and sc_pair_sign
for public test vectors only. Its raw seed pair is a different contract
from a ring PKCS#8 signing key. No private signing input is sent to it.

## Storage admission and release reads

The exact-toolchain-api manifest owner needs to lend the count, version,
component and target IDs and a commit span. Its ordered file rows need
exclusive UTF-8 key ends, SHA-256 pins, u64 sizes and executable flags.
The loan begins after validation and survives the last xtc_admit_step
completion, including a selected release read. Preserve duplicate field
errors and the separate public unchecked construction path. A reference
to decoded arrays alone cannot perform the admission check.

The NT filesystem owner needs root and child Directory handles,
metadata, stable identity, bounded reads, private children and files,
stream locks and ordered enumeration with timestamps. Windows prefix
and reparse semantics require observations on a Windows host.
