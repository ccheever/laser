# Proof emitter experiment

The first slice measures the literal projection separately from parsing.
The oracle compiles the original function text extracted from lean.rs.
It includes filenames from shared_derives, all ASCII bytes, multibyte
text, a seeded corpus and capacity checks. This gives early feedback
while Cargo builds. It cannot replace a crate-linked comparison.

The writer scans twice after base_validate so capacity refusal leaves
the loan untouched. No heap storage is needed inside cli_string.
The caller provides up to four bytes per input byte plus delimiters.
Snapshot 006 supplies UTF-8 validation unchanged. The directory and
layout graph examples provided ownership patterns. No code copied from
them. See LLP 0041.004 for portable index widths and LLP 0037 for why
cursor and capacity checks remain explicit.

## Checked terms

The new harness links the unmodified release crate with Cargo artifact
paths. Its 26 literals and 31 type vectors plus two misuse tests pass all
three arms. Mixed inputs in oracle/baseline.txt gave median samples of
7.70 ms for Rust and 16.17 ms for K per 10,000 owned results. K reuses a
962-byte destination then copies 418 bytes. Rust reports 484 bytes of
capacity for its owned result. This is an isolated baseline with host
copying and substantial timing variation. It does not establish parity.

Per LLP 0041's native port repairs the walker uses unbounded call-local
arena storage, checks pushes and frees it at return. Byte jobs cost eight
bytes each while pending. A stack of suffixes avoids native recursion.
