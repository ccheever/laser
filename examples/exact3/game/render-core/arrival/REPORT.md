# Arrival group results

All seven files reached rung 3 under the matched stock failure rule.
Six Rust test files covering 2,001 physical lines were replayed. The
501-line arrival.rs remains partial. No file moved to complete.
Rungs 0, 1, 2 and 4 have no rows.

## Work moved to K

* Registrar now checks payload size and sets the arrival flag in a
  single K call using the live Registered header. Its payload token
  retains the same renderer and owner. Geometry borrows that header
  after admission. K sums attribute widths and returns both backing
  sizes. Publication follows Rust write order, including overflow.
* The shared Producer subscription table installs event 1 and resolves
  Pending. A K change record supplies the empty spans, tick values and
  restart flag. The adapter calls the external producer.
* The K shelf cursor owns the previous and next positions, wake list,
  owner and scope, slot growth and release decisions. Rust slots keep
  only the shelf reference and captured callable. K orders and
  deduplicates each ready prefix in place.

## Checks on compiler 3214567e

* Before editing, the whole baseline passed 15 replay tests with
  737 vectors, 24 directed faults and 19 bypasses. Its mutation
  receipt recorded 181 of 187 faults rejected. Both exhaustive laws
  passed. Stock and adapter had the same missing-Bun failure.
* After editing, 19 replay tests covering 737 vectors and two direct
  registration and callback import tests passed native O3, ASan/UBSan,
  Pilot and Wasm. The lead's shared contracts passed nine tests per
  target. Lean approved 127 of 252 group sites and 2,356 of 3,169
  joined sites on each of native64 and wasm32. Remaining checks stay
  in the executable. Vendored base text matched snapshot 007.
* The check rejected 32 directed faults and 239 of 243 sampled
  mutations. The four equivalent edits are in mutation-survivors.tsv.
  The queue, scopes and snapshot samples retain their baseline pin.
  The four new or changed files used two jobs and at most 40 faults
  each with a Wasm fast stage.
* Positive unmodified cases rejected all 24 skipped calls and 24
  substituted results. The release runs matched all 16 lifecycle
  snapshots, including reentrant registration and unwind.
* For each of four independent debug assertion and overflow settings,
  250,000 generated capacities, 250,000 publications and 358 boundary
  cases matched the Rust arithmetic, including partial writes after a
  caught panic. Each build used the same inputs.
* Across 38 default test programs stock and adapter each passed
  499 render-core cases and 236 exact-game-2d cases. Eight and two
  were ignored respectively. All 34 ordinary arrival cases passed.
* Both separately selected ignored shelf tests passed, for 36 arrival
  cases in total. The six-event law compared 3,266,103 frame/report
  pairs over 19,596,618 paired events and 56,458,680 invariant checks.
  The four-event law exercised 28,561 sequences and 384 permutations.
  The entire final check completed in one uninterrupted run.
* The paired benchmark used 21 measured triples and nine fresh
  processes per arm. Median paired K time was 76.38% lower than
  Rust KeySet and 139.40% higher than flat Rust. Median K peak RSS
  was 1,687,552 bytes. See paired.csv and memory.csv. These results
  cover ordering only.
* The Laser repository check passed, including 22 of 22 caps tests.

## Limits and diagnostics

The one source row still needs arbitrary foreign captures, Rc
identity and destruction, external Producer and Record loans, typed
retained draw cloning and mirror access. The published header and
hook table cover only part of these operations. See NOTES.md for the
missing provider loans. The compiler rejects the stored callable in
repro/closure.lsrk with `K line 2: expected one typed field per line`.
The provider's six-word AVL limits distinct scopes to 715,827,882.
Allocations near that limit were not exercised.

Both Rust runs failed exactly `every_test_file_is_registered`. No
runtime was installed or emulated.

    run the registration check with the workspace's Bun: Os { code: 2, kind: NotFound, message: "No such file or directory" }

The parent manifest stopped at `AssertionError: game/render-core/src/faults.rs`.
The shared inventory includes an extra empty line per file. This
group uses the brief's physical counts and invokes the lead's
unchanged production join in GROUPS.tsv order.

During development a publication fault changing only the epoch
escaped the ordinary fixture (`Refused replacements 20 of 21`).
The direct arithmetic comparison now observes every publication
field. The final replacement probe also forces the K success flag
false. Two preliminary mutation passes missed invalid cursor and
action inputs and a full wake buffer with a retained wait. Explicit
refusals and new boundary tests rejected all 40 final dispatch edits.
