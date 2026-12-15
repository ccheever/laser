# Game core queue

All seven assigned files reached rung 3 on K 2f0700f0 and Exact3
fa6a2bcc with Rust 1.100.1. Rungs 0, 1, 2 and 4 have zero rows as
highest rung.

| Status at rung 3 | Files | Rust lines |
|---|---:|---:|
| Complete | 2 | 333 |
| Replayed | 5 | 874 |
| Total | 7 | 1,207 |

K owns queue admission, recording leases, event and argument ordering,
pause and publication decisions, page layout and cursor release. Game
codecs and content edits run through provider requests and completions.
The adapter moves opaque Rust objects at K-selected indices and keeps
physical snapshot pins. Those providers remain outside queue coverage.
The earlier open-callback blocker is resolved. No assigned file is blocked.

## Evidence

- Native64 and wasm32 passed Lean and release builds. Each has 151
  approved sites and 83 residual checks.
- The Rust observer ran 25 cases with 190 calls and 51 distinct frames.
  The normalization probe passed nine cases. A million comparisons per
  byte entry included 651,266 decodable and 348,734 malformed inputs.
- All 84 K cases passed on optimized native, sanitized native, Pilot
  and Wasm. All 53 targeted mutations were rejected.
- Integrated core passed 887 cases with 19 ignored. Replay passed 147
  with none ignored. All seven two-contact held cases passed.
- All 19 adapter omissions changed the observed result. Eight diagnostic
  lines matched stock Rust, including panic and refusal messages.
- The 170-source join checked with zero diagnostics. The queue ledger
  and shared group inventory passed. The full command used a fresh
  scratch tree. The replay stages were extended and rerun there as
  the automatic search found missing cases.

## Limits and failure history

The separate automatic sweep rejected 143 of 144 changes with no
timeouts. The inputs run exited nonzero with
`40 seeded, 39 refused, 0 timed out, 1 SURVIVED`. A 13-byte event
contains no pointer body. Both versions refuse it, as documented
in mutation-survivors.tsv. The extra command propagates that exit.

A million-case comparison first found case 197 with
`left: 761, right: 4294967295`. A trailing byte after a reserved
message now fails framing before policy. A parallel attempt stopped
with `FileNotFoundError: admissions.txt`. The check now reads committed
vectors while the observer regenerates them independently. The older
registration and aggregate ledger failures are resolved. research.md
records their output and the earlier mutation misses.

A recording can span pages. Each individual page and pending byte loan
must fit the 32-bit slice interface. Tests exercise boundary arithmetic
without allocating a multi-gigabyte object. The release benchmark over
256 batches had a median paired runtime ratio of 4.32 on a noisy shared
host. The adapter requested 23,649,280 bytes against 4,581,376 stock.
These are cumulative allocator requests. Keep shipping Rust.
