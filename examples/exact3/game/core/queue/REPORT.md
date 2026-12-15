# Game core queue

The [audit response](AUDIT-RESPONSE.md) covers F1 through F5. All
seven assigned files reached rung 3 on K 9d7587d8 and Exact3 fa6a2bcc
with Rust 1.100.1. Rungs 0, 1, 2 and 4 have zero rows as highest rung.

| Status at rung 3 | Files | Rust lines |
|---|---:|---:|
| Complete | 2 | 333 |
| Replayed | 5 | 874 |
| Total | 7 | 1,207 |

K owns admission, lease transitions, pending event and argument order,
pause and publication decisions, trace headers, cursor validation and
release. Rust lends fields, applies K's insertion indices, keeps typed
event pins and maps refusal codes to the public errors. Game codecs
and content operations remain provider calls. No assigned file is
blocked. The coverage table names these boundaries.

## Evidence

I exported e648adcf3 with git archive on Linux x86-64. The standalone
build passed with RUST_TREE unset. The full check and both benchmark
workloads ran from the archive. All 41,621 file and symlink entries
matched the initial manifest afterward. The separate automatic search
used the same implementation and tests with RUST_TREE unset. I verified
the compiler pin, Rust version and Exact3 pin and copied the scratch
receipt into this directory. The reviewer previously verified the older
revision on macOS arm64. I did not rerun this revision on macOS.

- Native64 and wasm32 passed Lean and release builds. Each has 157
  approved sites and 91 residual checks.
- The Rust observer ran 25 cases with 190 calls and 51 distinct frames.
  Nine normalization cases passed. A million comparisons per byte entry
  included 651,266 decodable and 348,734 malformed inputs.
- All 91 K cases passed on optimized native, sanitized native, Pilot
  and Wasm. All 69 targeted changes were rejected.
- Integrated core passed 887 cases with 19 ignored. Replay passed 147
  with none ignored. All seven two-contact held cases passed.
- All 20 early returns and all 20 changed native results were detected.
  Eight diagnostic lines matched. A 4 GiB unrecorded event followed
  by a press, capsule check and start matched stock.
- The 189-source join checked with zero diagnostics. The aggregate
  ledger accepted the receipt and contained each assigned path once.

## Limits and failure history

The separate automatic search exited 1. It rejected 146 of 147 changes
without a timeout. The inputs run reported
`40 seeded, 39 refused, 0 timed out, 1 SURVIVED`. At exactly 13 bytes
a pointer body cannot fit. Both versions refuse it. See
[the equivalent changes](mutation-survivors.tsv).

With M09 injected, the dirty-table replay initially reported
`FAIL test_gc_queue_dirty_tables` and 87/88. The correct K passes.
With six answers computed in Rust the new probe stopped with
`AssertionError: ('is_paused', 'gc_sim_is_paused', 'missing K call')`.
The original adapter exited 101 at 4 GiB with
`a length fits in 32 bits: TryFromIntError(PosOverflow)`. Typed
admission no longer needs that encoding. Wire loans still require u32
sizes and the debug usage query still calls the same Data encoder as
stock. The 4 GiB regression avoids copying the body into a recording.
Earlier failures and their corrections are in [research.md](research.md).

The release press benchmark had a median paired time ratio of 1.014
on the shared host. Integrated requested 4,214,784 bytes against
4,581,376 stock. The separate ordered-message workload no longer
rebuilds the whole queue per append. Its cumulative requested bytes
remain higher than stock. Keep shipping Rust.
