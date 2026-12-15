# exact-data-crypto in Laser K

The original crate is the reference. Only the oracle uses Rust. All lengths and indices are u32. Output storage belongs to the caller. K allocates temporary blocks and decides when to publish. No borrowed view survives a call. A trap discards unpublished work.

| Rust public item | K interface | Owner |
| --- | --- | --- |
| AgentStream (Clone, Debug) | crypto stream word buffer, copy by value | Caller keeps the opaque snapshot. K alone constructs and advances it. |
| AgentStream::new(seed, label) | crypto_new | K validates UTF-8 and pads the seed and nonce. |
| AgentStream::fill | crypto_fill | K owns counter, cached block and cursor. Caller owns destination. |
| Sha (Sha256, Sha384, Sha512) | CRYPTO_SHA256, CRYPTO_SHA384, CRYPTO_SHA512 | K algorithm tags in bits |
| digest | crypto_digest | K selects SHA-2 and writes 32, 48 or 64 bytes. |
| MAX_RANDOM_BYTES | CRYPTO_MAX_RANDOM_BYTES | K constant for consumers. The stream itself has no draw cap. |
| format_uuid | crypto_format_uuid | K writes 36 UTF-8 bytes or returns zero on bad size. |
