# Rust controls for the borrowed counters trial

I favor **tuned** as the primary Rust entry. All three use the same
Darwin arm64 packet and result-slot ABI. Only controls.rs belongs in the
comparison. checks/ contains my private tests and measurement notes.

## Authoring record

Local shell times on December 19, 2026, Pacific. I opened the brief at
19:08:12, had the first implementation by 19:09:28 and a working private
test and timing harness by 19:10:06. I fixed the implementation at
19:14:58, about 6 minutes 46 seconds of design, coding and tuning. Expanded
checks and module verification ran through 19:16:31. The first build
invoked the harness before I had written it. The first performance obstacle
was the dependency chain when many keys update the same bin. The first
vector implementation also rescanned the full prefix on late failure.

## Design

- **ordinary** uses a safe Rust function after converting the input. It
  splits the slice, checks every key in order, then uses get_mut and
  wrapping addition. The redundant update range check survives in assembly.
- **tuned** checks key zero first. NEON computes bounds for 32 keys per
  block, with overlapping loads only inside the key extent for tails.
  A failed block is localized with at most two 16-key masks. Each set
  nibble marks a bad key, so trailing zeros identify the first failure.
  For fewer than 16 keys a failed vector check falls back to scalar order.
- Equal extrema collapse the whole update into one wrapping add. For at
  least 16 keys spanning at most 16 consecutive bin positions, NEON table
  lookups count two bins per byte, one per nibble. Each lane receives at
  most 15 increments before widening, and low-byte subtraction is exact
  for offsets 0 through 15. This beats my first attempt with a separate
  compare per bin on the wider hot ranges in local runs. A scalar tail
  handles leftover keys. The other path unrolls eight ordinary increments
  in order. No path writes packet data before successful validation.
- **required_calls** uses the identical algorithm through two private
  non-inlined Rust helpers. Even a successful empty call performs both
  calls. A bad cut skips both, and bad keys skip the second. The object
  shows exactly two call sites and no undefined symbols. The optimizer
  chooses the internal calling convention and register allocation.

## Verification and local timing

Rust 1.97.0, aarch64-apple-darwin, LLVM 22.1.6. From the rust directory
run these commands to reproduce the checks and optional timing run.

```sh
export TMPDIR="$PWD"
rustfmt --edition 2024 --check controls.rs
sh checks/run.sh bench
```

The script builds the library with rustc --edition=2024 -C opt-level=3
-C target-cpu=native -C panic=abort and links a separate harness. I also
compiled a library containing just `pub mod controls;` with these flags and
-D warnings. Both objects had 5,760 bytes of text and constants, no data,
and 128 other bytes per size. The tuned stack frame is 80 bytes. The
two-call version uses 48 bytes plus at most 64 inside its update. Ordinary
uses no stack frame.

All three tests passed. Each checked 57,588 calls per entry against
independently counted results or repeated updates. Cases include null
empty input, bad cuts including u32::MAX, all first bad positions through
180 keys, random offsets, incomplete tables, intervals crossing 255,
adversarial repeats through 262,145 keys, wraparound and 10 consecutive
updates on each of 65 bin widths. The second run deliberately changed
the upper halves of x1 and x2 in assembly. The third enabled debug
assertions and overflow checks. I checked full buffers and the returned
status and slot. Error-path write avoidance follows from control flow.
I did not instrument stores or allocate a maximum-length packet.

checks/final.txt records exploratory medians in ns/call for seven runs
rotating entry order on reused storage. Columns give key count, requested
bins, active width, first active bin, failure mode, ordinary, required_calls
and tuned. Count zero denotes the mixed 0 through 33 case with bins capped
at 33. Failure modes 0, 1, 2 and 3 mean valid, first, last and random.
For 4,096 keys and 4,096 bins I saw about 915 ns tuned and 2,074 ns
ordinary. For 4,096 keys using four of eight bins I saw 284 and 3,872 ns.
First-key failures sometimes favored ordinary. The cores and clock were
uncontrolled and repeated runs varied substantially. These are authoring
observations only. The comparison driver should measure all entries afresh.

The tuned implementations rely on unsafe raw indexing after validation
and on little-endian arm64 NEON. Wide but sparse hot sets use ordinary
scatter, and the packed update may touch zero-delta bins inside the actual
extent on success. I used no heap or mutable globals in the controls.
