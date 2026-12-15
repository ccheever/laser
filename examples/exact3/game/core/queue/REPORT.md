# Game core queue report

All seven assigned files reached integration on K 2f0700f0 and Exact3
fa6a2bcc. The highest rung is 3 for 1,207 Rust lines. Rungs 0, 1, 2
and 4 have zero rows as highest rung.

| Status | Files | Rust lines |
|---|---:|---:|
| Complete recording implementation | 1 | 137 |
| Partial simulation input implementation | 1 | 196 |
| Replayed Rust tests | 5 | 874 |

## Checks

- Lean and release builds passed for native64 and wasm32. Each target
  has 136 approved and 75 residual sites.
- The observer replayed 25 Rust cases with 190 calls and 51 distinct
  admission frames. The normalization probe passed nine cases. The
  76 K cases passed on optimized native, sanitized native, Pilot and
  Wasm. All 36 targeted mutations were refused.
- The core adapter passed 887 tests with 19 ignored. Replay passed 147
  with none ignored. All seven two-contact held tests passed.
- The combined 140-source K check passed with zero diagnostics. The
  local ledger matched the seven paths and pinned line counts. The
  repository gate passed 22 tests, issue format and reference checks.

The stages ran separately, reusing identical native artifacts across
the compiler update after byte comparison. See evidence.json for the
commands and counts. Keep shipping Rust. On the shared host the paired
median runtime was 2.57 times stock. Over 256 batches the adapter
requested 12,734,976 bytes from the Rust allocator and stock requested
4,581,376. Repeated stock timings varied substantially.

## Remaining limits and failure output

- The game-specific decoder, content editor, typed event and argument
  allocations and physical snapshot pins still need Rust. Open dispatch
  in sim/inputs.rs needs a schema-specific alternative and a typed value
  store. The minimal function parameter fails with
  `[LSR0005] expected type; found \`fn\``. The lane's BLOCKERS.md gives
  the reproducer. A packed log loan is limited to 32-bit lengths.
- The extra automatic mutation sweep rejected 139 of 144. The input
  file reported `40 seeded, 35 refused, 0 timed out, 5 SURVIVED`.
  The five equivalent changes are explained in mutation-survivors.tsv.
  The sweep propagates its nonzero exit.
- The shared ledger failed before queue with
  `AssertionError: ('delivery', '378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe')`.
  The lead must reconcile the older receipt. No shared files changed.
- Before the Bun selection fix the suite twice reported
  `test result: FAILED. 558 passed; 1 failed; 17 ignored` and
  `Bun 1.3.14 is older than the pinned Bun 1.4.5`. The complete
  pinned run passed. Earlier verification failures and mutation misses
  are recorded in research.md.
