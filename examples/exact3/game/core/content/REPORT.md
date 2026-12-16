# Game core Content on compiler 3214567e49

## What moved

No row changed status. Both requested rows remain partial at rung 3.
They use the lead's shared providers through the production join and
independent sibling imports. No shared types were redeclared.

* **game/core/src/content.rs** in 45559df3bc now runs Ordinary setup
  and tick with game tag 2. K validates the u32 field, fills the Blob
  from the published row prefix, admits the edit and advances the
  game clock. The initial argument remains pinned. The original game
  and K agree on 48 observations across zero, one, seven and 64 bytes.
  The generic Cargo path now sends the initial four-byte word through
  the shared codec before invoking a computed maker. Load uses that
  codec to decode and re-encode setup and current words separately.
* **game/core/src/authoring.rs** in d66acaa203 binds the same game
  tag to the original package-qualified list. K validates IDs and
  member counts, chooses the rate and page size and emits the wire
  shape of Args. The resulting description digest matches the stock
  value 5622215898583403911, including the two original names that
  the save format omits. Blob is a regular resource in Ordinary.

The two closed operations run in the additional reference harness.
The Cargo runtime claim covers only the observed generic calls.
The provider has no binding for the computed game's setup or tick,
user-defined aggregate codecs, stored makers or typed World borrows.
Authoring still needs the game's typed descriptors and finalization
callbacks. NOTES.md specifies the missing provider interfaces.

## Coverage by highest evidence

| Rung | Files | Rust newlines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 3,711 |
| 4 | 0 | 0 |

| Status | Files | Rust newlines |
|---|---:|---:|
| Complete source | 1 | 148 |
| Partial source | 4 | 1,753 |
| Replayed tests | 4 | 1,810 |

The assignment counts 3,720 lines including terminal empty lines.
The rung covers only the named behavior in coverage.csv. The complete
source is authoring/command_value.rs. The four partial sources still
contain these mixed ranges, each counted in full.

* **authoring.rs** needs open Listing reflection and derived metadata
  to construct typed descriptions. This affects 289 of 659 lines.
* **content.rs** needs stored game-specific makers, retained typed
  resources and deferred publication. This affects 403 of 670 lines.
* **look_read.rs** needs the game's typed Data and Clone operations,
  dependency recorder and scope error bridge. This affects 21 of 112 lines.
* **look_rows.rs** needs heterogeneous typed storage and codec lifetimes
  for retained Rc values. This affects 53 of 312 lines.

See BLOCKERS.md for the exact ranges and the four K probes. The line
counts measure affected source. They include decisions K already owns.

## Verification

The check started from a clean archive of d66acaa203 with fresh Cargo
and compiler caches, compiler 3214567e49, Rust reference fa6a2bcc0b
and rustc 1.100.1 on Linux x86-64. No macOS host was available.

The first core suite reported `557 passed; 2 failed; 17 ignored`.
Both hierarchy source audits at core/tests/hier/reads.rs:476 failed
with `src/content_k.rs: No such file or directory (os error 2)`.
I had re-exported a harness function from an inline module. Commit
4ebe7647f7 moved that binding into the private replay harness. I
regenerated and compared the stock vectors, then resumed at the
adapter stage using that archive and the same verified K library.
The original Rust tests and both source audits stayed unchanged.

* The group joined 98 entries, 14 shared providers, the lead's wire
  error projection and three History declarations. Lean approved
  2,771 of 4,986 sites on native64 and wasm32 with 2,215 residual
  checks per target. The build without RUST_TREE reproduced the
  source and 227,238-byte Wasm byte for byte.
* The eight million generated comparisons matched stock Rust. The
  three argument and Blob series accepted 500,000 argument pairs, 857,142 Blob
  histories and a million digest calls. The endpoint matrix agreed
  on 6,272 cases with 1,036 acceptances. Additional checks covered
  45,056 refusals, 16,384 decimal writes and 100,000 queue operations.
* The 455 stock vectors matched both committed bytes and the adapted
  oracle. All 511 main cases, five direct import cases, four isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 200 targeted mutations and five separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 41 argument, resource and registration calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 55 Content bindings and two History
  bindings. The additional harness reached numeric classification,
  Ordinary execution and its registered authoring description.
  The four original Rust test files matched the pinned sources. The
  adapter caught 29 bypasses. Four Cargo runs detected skipped
  setup, load, digest and History calls in the original tests.
* The separate owner matched eleven histories in the native host,
  all three K test arms and Wasm. Its seeded model ran 100,000 steps.
  Bypassing any of the eight methods or either construction call
  broke the observation. The 29,989-byte Wasm driver approved 181
  of 278 sites, leaving 97.
* All five replacement controls in repro/substitute.sh detected
  incorrect answers after successful K calls. The original tests
  failed on an incorrect setup size, a wrong load argument and a
  fixed digest. Changing the first Ordinary argument or the registered
  tick rate changed only its corresponding stock observation.
* Seed 19 sampled the three edited production K files only. The last
  runs caught 22 of 24 edits with no timeout. The two surviving
  returns in roots.lsrk gave a nonzero kmutate exit. Their branches
  are unreachable after successful local shares and an identity
  restore. See mutation-survivors.tsv. Checking the original and
  admitted pause flags caught the other initial survivor.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

## Aggregate check

The lead's build without RUST_TREE passed at 03cc742837 with the new
Content join. The 245-source join approved 7,426 of 13,363 checks per
target with 5,937 residual. The 599,629-byte Wasm exported all 884
public functions. No shared files changed in this lane.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 12.976 ms
in Rust and 16.328 ms in K. Each checksum was 9530260944857441600.
The combined benchmark peaked at 11,520 KiB RSS. The measurement
covers hashing only on a shared machine with other builds running.
See oracle/benchmark-calls.txt.

## Process history

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
