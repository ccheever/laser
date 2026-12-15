# Game core content experiments

LLP 0041 parallel handoff and LLP 0041.004 target widths apply. The private
record calls and explicit wasm target require the ordered join in PLAN.md.
Use the lead's vendored game data digest and text directly. No new dependency.
The source hashes a length-prefixed byte slice, including for empty input.
15 Rust Content.add vectors matched, including two lifecycle blobs of 1024
bytes. Omitting the length failed the comparison. The first rustc invocation
failed with E0463 because Cargo used a separate dependency directory. The
harness now reads artifact paths from Cargo.

Measure 20,000 calls over one 1028-byte encoded lifecycle Blob per sample,
alternating order for nine pairs after a warmup. Compare checksums. Count
borrowed bytes and process peak RSS. This is a shared-host baseline only.

[Observed] The first nine pairs in oracle/baseline.txt gave median Rust
6.05 ms and K 7.71 ms, with identical checksums. Peak RSS 10752 KiB
covers the whole paired process including launch overhead. Each side
borrowed the same 1028 bytes and used scalar SipHash state. No parity claim.
