# exact-trust in Laser K

This zero-I/O port leaves the clock, network, durable storage and atomic persistence with the caller. K owns temporary storage, validation, signature work and publication decisions. The reference and test signing keys live only in the oracle. Fixed-width u32 indices address borrowed bytes. Times, byte totals and versions use u64. A trap discards unpublished work.

| Rust public item | K counterpart and ownership |
| --- | --- |
| ROOT_LIMIT, TARGETS_LIMIT, TIMESTAMP_LIMIT | TRUST_ prefixed K byte limits |
| MAX_ROLE_KEYS, MAX_SIGS_PER_ROLE, MAX_ROOT_STEPS | TRUST_ prefixed K capacity limits |
| CLOCK_SKEW_SECS, DEFAULT_AUTOMATED_MAX_AGE, DEFAULT_SIGNED_HEAD_MAX_AGE, MAX_SIGNED_HEAD_AGE | TRUST_ prefixed K time constants |
| Ed25519Verifier::verify, RingEd25519Verifier | trust_ed25519, statically bound K verification over borrowed key, message and signature |
| key_id, sha256_bytes, sha256_hex | trust_key_id, trust_sha256_bytes, trust_sha256_hex, K writes caller buffers |
| valid_origin_url | trust_valid_origin_url, K validates all bytes |
| Envelope, SignatureEntry | K payload range and ordered signature entries, preserving copies and borrowing input for the call |
| FreshnessPolicy (Automated, SignedHead) | K mode and max_age_secs from root |
| RoleKeys, PublicKeyEntry | K threshold, count and ordered key ID / public key entries |
| RootMetadata | K domain, channel, version, issued_at, expires_at, freshness, max_targets_validity and three roles |
| TargetsMetadata | K domain, channel, sequence, issued_at, expires_at, target, commit, manifest hash and size, optional core and qualification hashes |
| TimestampMetadata | K domain, channel, timestamp_seq, issued_at, expires_at, targets_sequence and targets_sha256 |
| parse_envelope, parse_root, parse_targets, parse_timestamp | trust_parse_envelope, trust_parse_root, trust_parse_targets, trust_parse_timestamp. K validates and indexes fields. |
| encode_envelope, serialize_root, serialize_targets, serialize_timestamp | trust_encode_envelope, trust_serialize_root, trust_serialize_targets, trust_serialize_timestamp. K emits canonical bytes. |
| TrustState | K snapshot with domain, channel, root version and bytes, both sequence floors and pins, optional epoch keys and time floor. Caller persists it. |
| TrustError (all variants), Display, Error | K status, role, detail and variant arguments. Diagnostic presentation belongs to caller. |
| VerifierPolicy, Default | K per-role check cap, default MAX_SIGS_PER_ROLE |
| VerificationCounts, Default | K counters for root steps, root checks and total checks, initially zero |
| VerifiedRoot | K authenticated snapshot, root, rotated flag and counts |
| VerifiedOutcome | K next snapshot, root, targets, targets hash, counts and warnings |
| UpdateError, Display, Error | K error plus optional authenticated prefix. Caller persists that prefix even on failure. |
| verify_root_self_signature | trust_verify_root_self_signature, K bootstrap checks |
| verify_root_chain | trust_verify_root_chain, K publishes only authenticated steps |
| verify_release | trust_verify_release, K stages release and publishes only on success |
| verify_update | trust_verify_update, K composes both stages preserving rotations |
