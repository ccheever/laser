# Controls audit response

The independent review of integration revision `03cc742837` found
four missing witnesses and a broken standalone join. It reported no
disagreement between the unmutated control policies and Rust. I kept
the policies, expanded their differential tests, and fixed the join.
The nine source rows total 3,279 lines. Each has one owner and a
runtime comparison through the K library.

## Findings and checks

| Finding | Change | Check |
|---|---|---|
| F-0 | Synced color common, math and transfer, plus motion math and spring, from the parent vendor tree. Added their libm dependencies. | `snapshots()` compares every color and motion file byte for byte with the parent and every base input with the newest published snapshot. The build runs with all assertions enabled. |
| F-1, m4 | Added menu titles at the edges of C0 and C1, including DEL both alone and inside a title. | Rust rejects `menu(U+007F)` and allows `menu(~)`. Raising the cutoff to 128 changes only the DEL case in the paired replay. |
| F-2, m6 | Added every ASCII key from space through DEL under four modifier sets. | Rust reserves the Meta + backtick chord and permits Meta + right bracket. Stopping one byte early in the blocked list admits the reserved chord. |
| F-3, m12 | Tried all twelve size names individually, plus unrelated names, on empty buttons, links and text. | A lone `min-height` supplies size and a lone `max-height` leaves an empty button unsized. Removing the former changes the accepted case. |
| F-4, m16 | Added `commandfor` with allowed and disallowed literal commands, a dynamic expression, and both labeled and empty content. | A labeled native button accepts `toggle-popover` and refuses `hide-popover`. Removing the allowed command changes that success to a context refusal. |
| F-5 | Recomputed the sweep on compiler Update 7. A clean target never loads results from the committed history. | The local cache checks the compiler identity, module, joined program, raw shared files, vendor files, schema, suite generator, tests, vectors, mutation tool, seed and sample size. Evidence distinguishes fresh sweeps from reuse. |
| F-6 | Replaced the private motion math with the parent wrappers for the six shared libm functions. | `oracle/math` compares the linked motion exports with libm 0.2.16 and records host math differences separately. NaNs compare by class, all other results by bits. |

The Rust capture added 138 placement, 375 shortcut, 48 size and 18
native-button packets. All 579 are in `oracle/vectors.tsv`. Each
full run of `oracle/audit_faults.py` within `check.sh` first requires
the eight paired witnesses to pass. It then builds the four faults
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
  compare the same adapter with Rust using eight-byte windows. Private
  syntax packets are single u32-addressable typed trees. No test
  allocates a 4 GiB tree.
* The adapter retains the caller services listed in the coverage
  ledger and README. No serde or platform I/O performs control policy.
  The reviewed functions have no target-specific f32 min/max ties or
  arithmetic that selects behavior by the Rust overflow-check setting.
  Both stock suites pass, so no failure-set exception is necessary.
* The typed syntax and plan services remain with their declared owners.
  No controls row waits on moving a Rust callback or buffer to K.

## Results on Update 7

The standalone sweep ran `python3 -B oracle/faults.py` against all 18
files on the new pin. Of 54 seeded faults, 52 were detected. The two
equivalent guards remain explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The history in [oracle/mutations.json](oracle/mutations.json) contains
each source line, changed expression, measured time and result. The
subsequent archive run can reuse those local results after comparing
the entire fingerprint. All four targeted faults run again regardless.

All six motion operations matched all 16,404 libm cases per operation.
The Linux host's corresponding functions differed from libm on 773
exp, 5 expm1, 103 log, 389 sin, 411 cos and zero sqrt results. Each
difference measured one ULP. This comparison checks the motion
provider directly, independent of which spring properties a particular
button reaches.

Both the Rust-free and full runs passed in the exported tree at
`7d396d9d15`. All 63,265 tracked files matched their Git blobs afterward.
The parent join checked all 553 inputs without exclusions. The current
[coverage ledger](coverage.csv) records controls.rs and menus.rs at
rung 3 with the paired regression tests in place. The other seven files
retain their confirmed rung. Detailed counts are in [REPORT.md](REPORT.md)
and [evidence.json](evidence.json).
