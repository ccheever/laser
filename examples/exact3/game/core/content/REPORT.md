# Game core Content on compiler 3214567e49

## What moved

No row changed status. The two requested rows now use the shared
argument and payload providers. The group imports the published
definitions through the lead's source join and tests sibling imports
separately. No shared declarations were added to Content.

* **game/core/src/content.rs** remains partial at rung 3. Commit
  da830ea21d separates setup and current arguments on four-byte loads
  and hashes the canonical bytes of game resources in a detached K
  pool. The game still supplies its decoder. The closed Blob maker
  reads the immutable setup value. Commit 056cfb2b16 adds GcLiveSeal
  for the closed native game. K keeps the argument state and sealed
  resource claims across calls. Capture, open and fork share a single
  allocation. The last branch can read its bytes after the other
  three claims retire. The digest stays separate from the byte root.
* **game/core/tests/content.rs** remains replayed at rung 3. Commit
  84d2584e68 adds three NoContentSetup and eight Blob histories to the
  stock observations. They cover changed arguments including zero and
  u32::MAX. Opening and loading do not repeat setup. Reload rebuilds
  the Blob with the sealed argument even when the current one differs.
  The original Rust tests remain unchanged.

The published records cover one decoded scalar and an ordinary byte
payload. A typed World borrow still needs the original registered
resource. The live Rust adapter retains its Rc, identity, game-specific
Clone and drop behavior, makers, decoders and deferred installation.
The native and portable owner checks are separate from the Cargo
runtime evidence. NOTES.md specifies the missing interfaces.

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

The first clean run used the archive at 84d2584e68 with fresh Cargo and
compiler caches, compiler 3214567e49, Rust reference fa6a2bcc0b and
rustc 1.100.1 on Linux x86-64. No macOS host was available. Commit
5794d92ccf extends only the owner checks, the supporting evidence
and documentation. The owner stage and evidence writer ran from a
fresh archive of that extension against the clean run's outputs.
A second full run from 056cfb2b16 included the native owner in
check.sh. Repeating the extended owner stage on that run gave a
byte-identical evidence.json and the same aggregate ledger. The
archives, compiler and checker hashes stayed stable.

* The group joined 95 entries, six shared providers and three History
  declarations. Lean approved 2,647 of 4,769 sites on native64 and
  wasm32 with 2,122 residual checks per target. The build without
  RUST_TREE reproduced the source and 212,370-byte Wasm byte for byte.
* The eight million generated comparisons matched stock Rust. The
  three new series accepted 500,000 argument pairs, 857,142 Blob
  histories and a million digest calls. The endpoint matrix agreed
  on 6,272 cases with 1,036 acceptances. Additional checks covered
  45,056 refusals, 16,384 decimal writes and 100,000 queue operations.
* The 450 stock vectors matched both committed bytes and the adapted
  oracle. All 503 main cases, two direct import cases, four isolated
  bounds checks and three History cases passed optimized native,
  ASan/UBSan and Pilot. All 178 targeted mutations and five separate
  guard removals were detected. Wasm ran 108 ordinary, 68 delivery
  and 31 argument and resource calls. The release Rust adapter type
  checked for Wasm. Its bake probe matched three requests, and its
  release game matched all three presentation scopes.
* Core passed 887 tests with 19 ignored. Scene passed 127 with two
  ignored. All 27 selected Scene Text tests passed. Each assigned
  test called K, with 19 in Content, 27 in initializers, four in bake
  and five in rows. Cargo reached 54 Content bindings and two History
  bindings. The oracle also exercised numeric classification directly.
  The four original Rust test files matched the pinned sources. The
  adapter caught 26 bypasses. Three additional Cargo runs detected
  skipped argument, digest and History calls in the original tests.
* The separate owner matched eleven histories in the native host,
  all three K test arms and Wasm. Its seeded model ran 100,000 steps.
  Bypassing any of the eight methods or either construction call
  broke the observation. The 29,989-byte Wasm driver approved 181
  of 278 sites, leaving 97.
* Both replacement controls in repro/substitute.sh detected incorrect
  answers after successful K calls. Substituting the current argument
  for the sealed one produced ContentMismatch in the original save
  test. Replacing both digests with 42 produced "changed content
  loaded" in the original mismatch test. See research.md for output.
* Seed 19 sampled the three edited production K files only. The last
  runs caught 22 of 24 edits with no timeout. The two surviving
  returns in roots.lsrk gave a nonzero kmutate exit. Their branches
  are unreachable after successful local shares and an identity
  restore. See mutation-survivors.tsv. Additional full-capacity and
  inactive-view cases caught the two other initial survivors.
* The offline repository gate passed 22 budget tests, issue formatting
  and LLP validation. The lead's group ledger validated 166 paths.
  All nine Content rows matched their kinds, newlines, rungs and status.

## Aggregate check

The lead's build without RUST_TREE passed at e8e8008207 with the new
Content join. The 230-source join approved 7,255 of 13,035 checks per
target with 5,780 residual. The 585,175-byte Wasm exported all 873
public functions. The lead's change in 1c8318c03b fixed the earlier
probe error for the unknown type `GcStatus`. No shared files changed here.

## Benchmark

Nine paired samples of 20,000 content hashes gave medians of 14.215 ms
in Rust and 20.449 ms in K. Each checksum was 9530260944857441600.
The combined benchmark process peaked at 9,984 KiB RSS. This measures
hashing only. Other checks were running on the shared machine.
See oracle/benchmark-shared.txt.

## Process history

Earlier failures and recoveries remain in research.md, BLOCKERS.md
and AUDIT-RESPONSE.md. The direct --owner import of the published
executable dependency still fails. The working private entry uses
the lead's source projection. The ordinary sibling imports pass.

An early npm run in a previous pass triggered an automatic npm version
GET to registry.npmjs.org/npm, contrary to the lane's network restriction.
Subsequent npm checks used offline mode with the notifier disabled.
No compiler edits, installs or pushes were made.
