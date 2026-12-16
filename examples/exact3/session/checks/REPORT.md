# Session checks

The experimental branch is lane/session-g-checks. Shipping Rust stays.

| Rung | Rust files | Lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 3 | 732 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

No rows raised. Two partial source files cover 586 Rust lines, with
one replayed test file covering 146. All six shared interfaces are
in use. Commit 413cda8c08 retains the K carrier count, uses the K
event as the hit index and transfers entire hit and error logs only
after observation. Commit 0b9c2f827d publishes generated SesBody
and SesBodyError records directly at the boundary. No shared layout
was redeclared.

Rust still projects the public enum and external scalar variants,
lends backing, holds the mutex and typed engine objects and makes
the synchronous call. A single u32 tape or packet can fill up before
the Rust input limit. The precise requests for paged storage and
resident handles are in NOTES.md. See BLOCKERS.md for reproducers.

K passed 295 cases each under native O3, ASan and UBSan together,
Pilot and Wasm. Lean approved 340 and retained 347 sites per target.
Rust reproduced 276 vectors. The native differential matched one
million cases for each of three request entry points and all
1,112,064 Unicode scalars in two positions. The adapter probe detected
all 35 individual skips and all 35 replaced answers. The ten updated
targeted mutations were rejected. The other 34 retain prior results.
The 16 new sampled edits yielded 13 refusals and three equivalents.
The 40 retained samples include 39 refusals and one equivalent.

The seven-group build through jobs passed both targets with 3,469
approved and 2,333 residual sites. All 49 shared records passed
portable and Rust binding tests. The 17-group join stopped at
editing's stale copy of forma/edit/packet.lsrk. The earlier join
at aa4e82d684 stopped in origin. One early scratch symlink directed
a result to the lead's joined.json. I restored the original bytes,
checked them against Git and removed the scratch link. The new
oracle/join.py links only named inputs. The interrupted integration
merge was recovered from Git's merge tree and checked against the
working files before proceeding. A subsequent fetch and merge at
31a620780c brought no further session changes.

Median paired K costs were 40% higher for messages and 87% higher
for parse and match. The delivery difference of +1% is unresolved.
See bench.json and research.md for samples, dispersion and memory.
No panel or independent review ran under the lane restrictions.

## Unfiltered controls

After correcting TMPDIR, I reran the checks in stages on the same
scratch workspace. I checked session/src, session/tests and Cargo.lock
against the reference before reuse. I ran the stock controls before
installing the K adapter and verified both pins and the host when
combining the results. See evidence.json for the commands, failure
text and case names. Both runs gave these totals.

| Package | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-session | 427 | 16 | 76 |
| exact-session-verify | 114 | 6 | 16 |
| exact-session-host-engine | 14 | 0 | 0 |

All four assigned fault cases and 18 driver cases passed with K.
The same 22 tests failed with each implementation. The session child
runs added one pass and one failure on each side, counted separately.
The comparison passed. Raw session and verifier runs exited 101.
Rung 3 stays blocked. Missing Playwright Core, selection ambiguity,
Notes and record fixture expectations and the static inventory are
among the stock failures. Neither the tests nor upstream dependencies
were changed to make them pass.

The final repository check exceeded 60 seconds. Seven budget categories
passed. The other components passed individually, including 22 cap
tests, issue formatting and 2,475 references across 337 LLP documents.
The remaining work is with the owners named in NOTES.md and the stock
test and dependency owners. No change to shipping code is proposed.
