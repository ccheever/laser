# Arrival group results

All seven rows have rung 3 integration evidence under the matched
stock failure rule. Six Rust test files (2,001 physical lines) were
replayed. The 501-line source file is partial. No row is at rung 0,
1, 2 or 4. The source stays experimental.

## Checks

- The 737 vectors passed 15 tests on native O3, ASan/UBSan, Pilot
  and Wasm. Lean approved 100 of 211 sites per group target with
  111 residual checks. The complete production join verified on
  native64 and wasm32 with 2,269 approvals and 788 residuals each.
- The checks rejected 24 directed edits, all 19 individual K entry
  bypasses and 181 of 187 sampled mutations. The other six are
  documented in mutation-survivors.tsv. All 40 sampled queue edits
  were caught. The release comparison matched 16 capture and unwind
  snapshots.
- Across 38 default test programs stock and adapter each passed
  499 render-core cases and all 236 active exact-game-2d cases.
  Eight and two were ignored respectively. The 34 ordinary arrival
  cases passed, including three unit tests. Both ignored shelf laws
  also passed when selected separately, for 36 arrival cases in all.
- The six-event law compared 3,266,103 frame/report pairs over
  19,596,618 paired events and 56,458,680 invariant checks. The
  four-event law checked 28,561 sequences and another 384 permutations.
- The timing and memory runs are in paired.csv and memory.csv.
  On this host K took 42.85% less time than the original KeySet
  drain and 521.71% more than the flat Rust control. Median K process
  peak RSS was 1,736,704 bytes. This is an ordering benchmark only.
- The Laser repository gate passed, including all 22 caps tests.

## Limits and diagnostics

Rust retains captured callbacks, Rc identity and destruction, the
typed Producer and Record loans, snapshot cloning and backing storage.
The compiler refuses a function field in Waiting with
`K line 2: expected one typed field per line`. The lifetime probe
covers delivery, cancellation and unwind within one scope.

The entire Cargo suite is not green. Both trees failed exactly
`every_test_file_is_registered`. No runtime was installed or emulated.

    run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }

The shared inventory checker stopped at
`AssertionError: game/render-core/src/faults.rs`. The values group
uses physical counts and the shared inventory includes an extra
empty line. This group uses BRIEF.md counts. Its integration driver
calls the lead's unchanged join and overlay in GROUPS.tsv order.
NOTES.md records the request to reconcile the ledgers.

The checks ran in stages during development. The integration run
started before the reporting and lifetime drivers were finished.
The committed evidence combines their outputs for that same archive.
The final shell wrapper has not been rerun as one uninterrupted job.
During the mutation run the shell reread an edited wrapper after the
Python sweep finished and reported `line 27: unexpected EOF while
looking for matching single quote`. The current script passed
`bash -n`, the group check verified the completed sweep receipt
and the benchmark mode passed. The initial row reborrow error
`LSR0105 expected SlabView[RcShelfLink], found Slice[RcShelfLink]`
was resolved by keeping the exclusive loan in the private helper.
