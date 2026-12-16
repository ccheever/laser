# Queue blockers

* There are zero real dependents of exact-loop at the pin. PLAN.md excludes the package binary as a substitute. The integration rung cannot be earned here.
* The gate module is absent from the landed K groups. Continuation 32 needs a GateReport with nested verdict, index, timings, findings, misses, costs and interruption status. The original callback and sibling checks remain. The adapter still holds Git output and path objects, performs callback iteration and some error handling, reads clocks and encodes the three gate-owned values. A passing library overlay does not establish a thin adapter.
* The unmodified receipt target exits 101. Stock output reads `test result: FAILED. 13 passed; 27 failed`. Twenty-six failing cases contain `sh: bun: command not found`. The saved unit verdict test at queue_receipts.rs:179 prints `assertion 'left == right' failed`, left 0 and right 1. It also invokes Bun. Its panic alone does not establish the cause. No installation or fixture changes made.
* A disposable copy of the lead check stops in oracle/check.py before tests with `AssertionError: ('inventory', 'rows in both ledgers')`. The aggregate ledger belongs to the lead. The group can still build the graph and execute the shared probe.

## Friction

The Rust refusal classifier uses strip_prefix. The smallest triggering expression is

```text
pub fn test_lo_queue_empty() -> bool:
    let reason=b""
    return reason.eq_at(0,b"check-failed:")
```

The first empty replay produced `Trap(Bounds { detail: "slice.eq_at(0, len=13) out of bounds (slice len=0)" })`. The port uses `if reason.len>=13 and reason.eq_at(0,b"check-failed:"): return 1`. A nontrapping starts_with would express a miss for a short slice.

The stepper uses `var row: FixedArray[u64,14]=fixed_new()` then nested loops of byte stores for the little-endian verdict. The corresponding input reader accumulates shifts. A checked little-endian u64 read and write pair on a byte slice would remove both loops. Imported LoSpan works with the current compiler. The remaining word encoding follows PLAN.md.

While joining fragments a literal backslash-n in staged text led to `unexpected token in K`. The builder now joins physical lines and merges imports. An early Rust timing closure held mutable borrows across the effect loop (E0499 and E0502). A function with a single-call borrow fixed it. An early CLI link reported `Undefined symbols for architecture arm64`, including `_laser_lo_queue_walk` and `_qpolicy_lo_policy_batch`. The disposable overlay now uses a separate Cargo target and explicit binary link arguments.

No missing compiler feature prevented this run. No compiler changes were made.

## Files held back

The receipt target runs the pinned fixture programs. With no Bun
executable, the missing host capability is running `bun test`. The
small K consumers under repro show what happens once the fixture
fails. They are not substitutes for running the original tests.
Stage them beside queue.lsrk in the group build directory.

* loop/tests/queue_receipts.rs, 1,119 lines. The first failed-unit
  fixture invokes the gate before queue submit. Its passing command
  count is zero. See repro/receipts.lsrk and the stock panic at line 179.
* loop/tests/queue_receipts/preview.rs, 1,002 lines. The failed gate
  stops the follow-up preview comparisons. See repro/preview.lsrk.
* loop/src/queue.rs, 671 lines. The missing integration capability is
  a K gate producer with the report tables required by operation 4.
  With the current checkout, `laser check need_gate.lsrk` in a staging
  directory without the absent sibling reports
  `K line 3: …/gate.lsrk: No such file or directory (os error 2)`.
  See repro/need_gate.lsrk. This is a missing sibling implementation.

* loop/tests/queue_receipts/landing_timing.rs, 167 lines. The cold
  submit runs three Bun tests. Without the executable it cannot reach
  the second, warm landing. See repro/landing.lsrk. The K tests model
  the gate result, not a successful real-world timing measurement.

## Payload follow-up

A test expression `if n>>32!=65` was rejected with
`[LSR0010] mixing operator precedence classes requires explicit parentheses`.
The replay uses `if (n>>32)!=65`. The guard prevented a false green
run with zero failures and one rejected test entry. An early generator
build reported `expected u32, found usize` after its iteration limit
became configurable. The mode is now explicitly narrowed after modulo
five. The separate stock-answer control initially tried to extract
the queue body from the pieces source and stopped at
`ValueError: substring not found`. It now reads queue.rs directly.

A complete large-input interface would have to stream fields above
the u32 slice limit. The queue still uses contiguous buffers for
these. The gate dependency and callback loops remain independent
reasons to keep the source partial. There was no compiler crash or
loss of Lean approvals.

The timing selector bypass exposed a gap in the original inputs. The
preview test failed early in union checking, so disabling the timing
selector still yielded `test result: ok. 1 passed; 0 failed`. The
supplemental Git witness in oracle/concurrent.rs exercises the later
decision. No original case was removed or weakened.
