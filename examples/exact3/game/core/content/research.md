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

## Command shapes

[Observed] 229 command byte cases and 44 shape roots matched the Rust
decision categories on all three builds. Each of 16 independent edits to
the command or extent walks made its original case fail on all three.
The stack retains path steps on refusal. The ABI adapter translates the
typed result to Rust strings. Rust still owns the public description
projection and floating-point display. The iterative walker uses six u32
words per active level. The extent traversal has another three u32 words
per node and checks defaults before descending to siblings in reverse.
The first shift count written as 8 *% i inferred u64 and failed LSR0105.
Putting i first fixes the type.
