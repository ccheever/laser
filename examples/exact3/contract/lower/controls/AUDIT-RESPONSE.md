# Controls audit response

The independent review of integration revision `03cc742837` found
four missing witnesses and a broken standalone join. It reported no
disagreement between the unmutated control policies and Rust. I kept
the policies, expanded their differential tests, and fixed the join.
The nine source rows total 3,279 lines. Each has one owner and a
runtime comparison through the K library.

## Second review of `31a620780c`

The reviewer confirmed F-0 through F-6 and found three gaps in the
witnesses. The new Rust capture adds **285** unique packets. It retains
all 50,132 earlier packets. The unmodified K decisions agreed with Rust
on the new inputs.

| Finding | Paired Rust evidence | Refusal test |
|---|---|---|
| F-7, a2 | A root accepts `close-window=Meta+F12` and refuses `close-window=Meta+F123` with `lower-menu-keys`. | Allowing a fourth byte in the key changes the refusal. The 140 new shortcut packets also cover F0 through F40, longer numbers and different modifiers. |
| F-7, a4 | `Meta+Alt+Space` is reserved and `Meta+Shift+Space` is allowed. | Removing the Alt arm fails the fixed replay without relying on the generator. |
| F-8, a6 | A text heading at `3.5` requests title2, while `3` requests title3. | Accepting the whole interval from 3 up to 4 fails the first case. Fifteen new packets include the numbers immediately above 3 and below 4. |
| F-9, a12 | With no style rows or appearance, `number`, `tel`, `email`, `url`, `password`, `text` and `search` return 01. Appending x to each name returns 02. | The replay removes each name separately. The 130 new field packets also cover case, whitespace, alternative types and explicit appearances. |
| F-10 | The reviewer stopped the macOS run while harvesting. | No implementation change was requested. See REPORT.md for the clean Linux rerun and platform limits. |

`oracle/audit_faults.py` checks all 28 original answers before seeding
14 changes one at a time. Each run must produce exactly one differing
answer at its expected position. The generated comparison also tests
three-digit function keys, fractional levels and a million field cases.

The extra heading sweep exposed a missing capacity test. The new
`oracle/heading_limits.lsrk` exercises both sides of the guarded write
for a nested conditional. It tries every size from zero to 13. The
line 58 mutation from >= to > now fails.

### Private syntax packet note

Long fields for operations 2, 3, 26 and 27 are lent to K in parts.
The new adapter export and its tests are in `oracle/adapter/loans.lsrk`,
`oracle/loan_tests.lsrk` and `oracle/generated.rs`. The latter compares
Rust with eight-byte loans and streams 4,294,967,299 bytes through the
level reader. The general occurrence tree and the other operations
still have a u32 limit. See BLOCKERS.md for the remaining scope.

## First review findings and checks

| Finding | Change | Check |
|---|---|---|
| F-0 | Synced color common, math and transfer, plus motion math and spring, from the parent vendor tree. Added their libm dependencies. | `snapshots()` compares every color and motion file byte for byte with the parent and every base input with the newest published snapshot. The build runs with all assertions enabled. |
| F-1, m4 | Added menu titles at the edges of C0 and C1, including DEL both alone and inside a title. | Rust rejects `menu(U+007F)` and allows `menu(~)`. Raising the cutoff to 128 changes only the DEL case in the paired replay. |
| F-2, m6 | Added every ASCII key from space through DEL under four modifier sets. | Rust reserves the Meta + backtick chord and permits Meta + right bracket. Stopping one byte early in the blocked list admits the reserved chord. |
| F-3, m12 | Tried all twelve size names individually, plus unrelated names, on empty buttons, links and text. | A lone `min-height` supplies size and a lone `max-height` leaves an empty button unsized. Removing the former changes the accepted case. |
| F-4, m16 | Added `commandfor` with allowed and disallowed literal commands, a dynamic expression, and both labeled and empty content. | A labeled native button accepts `toggle-popover` and refuses `hide-popover`. Removing the allowed command changes that success to a context refusal. |
| F-5 | Recomputed the sweep on compiler Update 7. The fleet now requires validating committed history on clean targets. | The sweep records identify the compiler identity, module, joined program, raw shared files, vendor files, schema, suite generator, tests, vectors, mutation tool, seed and sample size. Evidence distinguishes fresh sweeps from reuse. |
| F-6 | Replaced the private motion math with the parent wrappers for the six shared libm functions. | `oracle/math` compares the linked motion exports with libm 0.2.16 and records host math differences separately. NaNs compare by class, all other results by bits. |

The Rust capture added 138 placement, 375 shortcut, 48 size and 18
native-button packets. All 579 are in `oracle/vectors.tsv`. Each
full run of `oracle/audit_faults.py` within `check.sh` first requires
these eight witnesses and the 20 second-round cases to pass. It builds each fault
individually and requires the exact mismatch bit for each. A compiler
error, a trap, or a failure of a neighboring input cannot satisfy this
test. The full K replay also consumes these vectors.

## Other review checks

* The separate stock and dependent suites use the runtime adapter.
  Each of the 41 operations gets two negative runs. One omits K and
  supplies an incorrect value. The other supplies the actual Rust
  answer captured for that input. The latter must fail the check that
  a successful native call completed on the invoking thread.
* Reply buffers grow up to the u32 ABI maximum. Public picker strings
  use bounded loans and retain byte counts in u64 across a token.
  Tests cross real 1 MiB boundaries, simulate counts at 2^32, and
  compare the same adapter with Rust using eight-byte windows.
* The adapter retains the caller services listed in the coverage
  ledger and README. No serde or platform I/O performs control policy.
  The reviewed functions have no target-specific f32 min/max ties or
  arithmetic that selects behavior by the Rust overflow-check setting.
  Both stock suites pass, so no failure-set exception is necessary.
* The typed syntax and plan services remain with their declared owners.
  No controls row waits on moving a Rust callback or buffer to K.

## Results on Update 7

The current 18 production records cover 69 seeded changes. Tests
refuse 67. The two equivalent guards are explained in
[mutation-survivors.tsv](mutation-survivors.tsv). Five families read
the new vectors. Their sweeps used `--fast`, two jobs, seed 41, eight
faults per policy and three each for the shared view and dispatch.
The other 13 keep their verified original results, pin, tool digest
and original suite digest. The new per-family digest covers exactly
the selected lines in replay order. The extra adapter sweep refused
all three changes. See [production history](oracle/mutations.json)
and [adapter history](oracle/loan_mutations.json).

All six motion operations matched all 16,404 libm cases per operation.
The Linux host's corresponding functions differed from libm on 773
exp, 5 expm1, 103 log, 389 sin, 411 cos and zero sqrt results. Each
difference measured one ULP. This comparison checks the motion
provider directly, independent of which spring properties a particular
button reaches.

See [REPORT.md](REPORT.md) and [evidence.json](evidence.json) for the
archive checks and current counts.
