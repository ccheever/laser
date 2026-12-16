# Engine input port

All seven assigned paths reach rung 2. Five production files remain
partial. The stock contract and native dialog failures block rung 3,
and five transfers still require the live Rust engine. No coverage row
was raised in this pass.

| Highest verified rung | Paths | Physical Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 7 | 4,273 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Gesture parsing and mounted height eligibility are complete (263 lines).
Both local drag cases ran in the integrated engine and their captured
inputs replayed in K (182 lines). The other 3,828 lines are the full
sizes of the partial files. The group has 1,566 production K lines,
including shared input records and excluding vendored sources.

## Work moved to K on compiler 335a4d45

| Rust path | New K ownership | Remaining transfer |
| --- | --- | --- |
| input.rs | Typed effect queue, named operation for the reorder subset, revision search, window names, haptic filtering, range parsing and rendering, checkbox and switch values | Live session action dispatch and application of route and window effects |
| submit.rs | Native owner for sorted compositions, retained UTF-8 bytes and comparison latch, literal work queue, ordered capture paths | Receiver authority and publisher acceptance |
| input_scroll.rs | First journal values by slot across retries, repeated-write comparison, action arity, clamping and result selection | Live window measurements after reach actions |
| reorder.rs | Generation-aware slot index, raw name comparison, property and key formatting, ordered publication batch | Session commit of virtual-list drops |
| host_commands.rs | Projected preorder stack, name table, duplicate rules, reveal position and scroll delta | Window-owned payload queue used by the terminal companion |

BLOCKERS.md gives the original line counts remaining in the installed
bridge, reduced probes under repro and the actual diagnostics. NOTES.md
requests the shared transfers from the lead. The checkout at 549c1a092f
lacks production data, routes, projection and publish directories.

## Checks

* The pre-change check on 335a4d45 matched the preceding results.
  The three vendored base files match snapshot 007. The pinned Rust
  revision is fa6a2bcc. The final lead join checked 139 inputs with
  zero diagnostics.
* Optimized native, forced ASan/UBSan, Pilot and wasm32 in Node each
  passed 167 K tests. A separate tree without Rust sources or RUST_TREE
  reproduced the source hash and the same tests.
* The Rust harness reproduced 196 gesture vectors, 186 domain rows
  and 99 captured observations from four stock cases. The native
  campaigns compare one million inputs apiece for six parser entries.
  Further runs cover a million receiver operations, a million float
  rows compared by bits, a million projected trees against a Rust
  model and a million control inputs. See research.md for which parts
  use extracted Rust and which use models.
* All 22 targeted mutations failed K assertions. All 320 sampled
  mutations were rejected. The unchanged gesture sweep retained its
  original compiler pin. Seven updated or new implementations were
  sampled again.
* The median of seven paired samples of 196,000 gesture calls was
  18.13 ms for Rust and 38.20 ms for K. Combined peak RSS was
  10,752 KiB. See oracle/baseline.txt for the raw measurements.
* Lean verification recorded 734 approved and 525 residual sites on
  each target. Runtime checks remain at the residual sites.
* The supplemental range plan passed against stock and the integrated
  engine. All 20 bypass probes passed their controls and rejected the
  forced answers. They demonstrate dependence on the selected K calls.
* The native library passed 81 tests including all five assigned cases.
  The additional native targets passed 45 and failed one. The default
  targets outside contract passed 248 with six ignored. The dependent
  exact-engine-worker passed all 41 tests. These configurations overlap.
* Repository checks passed 22 tests and verified 2,235 references in
  328 LLP documents with zero errors and zero unchecked references.

## Stock failures

The default contract target cannot initialize Links without clipboard
in core-link/tests/fixtures/body.expr:1. The native dialog audit at
audit_p2p3_regressions.rs:925 rejects navigationDetent and
navigationGrabber. The check requires the integrated failures to
match stock. Matching them does not establish rung 3. evidence.json
records the integrated result as `passed: false`.
