# Engine input port

All seven assigned paths reach rung 2. Five production files remain
partial. The stock contract and native dialog failures block rung 3,
and the partial files still need live engine operations. No coverage row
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
sizes of the partial files. The group has 1,898 production K lines,
including shared input records and excluding vendored sources.

## Shared state on compiler 3214567e

| Rust path | New K ownership | Remaining transfer |
| --- | --- | --- |
| input.rs | Publication and projection handles, shown queue order, frozen dialog prefix, turn handles and command drain | Session dispatch, mutable Turn payloads, Snapshot application, route and window effects |
| submit.rs | CeReceiver capture and refused revisions, sorted CeComposition rows, text spans, retained bytes and release latch | ReplyEpoch authority, live mounts and table publication |
| input_scroll.rs | Covered cache, generation-qualified ancestor matches, leaving headers and turn indices | Reader and header updates, Session measurements after reach actions and Value conversion |
| host_commands.rs | Pending and resolved packet arenas, stamped prefix, matching refusal, byte reclamation, projected preorder and child spans | Typed command drain, live reader, reveal_row and application scheme effect |
| reorder.rs | Existing generation-aware slot index, raw name comparison and ordered publication batch | Session commit of virtual-list drops |

DataPath is a trait bound on these implementations. There is no direct
trait call for ce_request_data to select. BLOCKERS.md gives retained
line counts and reduced probes. NOTES.md lists the missing operations
and the owner hooks needed in the lead's combined Rust adapter.

The full lead join at 03cc742837 reports a duplicate CeProjection in
types.lsrk and snapshot/mount.lsrk. The input dependency join includes
state, windows, fields, native, viewport, data and routes. It checked
147 inputs with zero diagnostics. The separate scratch Rust builds
exercise the input group's own storage adapters. The lead adapter
still needs to link the three owners and install their storage hooks.

## Checks

* The three vendored base files match snapshot 007. The pinned Rust
  revision is fa6a2bcc. The compiler pin is 3214567e.
* Optimized native, forced ASan/UBSan, Pilot and wasm32 in Node each
  passed 178 K tests. A separate tree without Rust sources or RUST_TREE
  reproduced the source hash and the same tests.
* The Rust harness reproduced 196 gesture vectors, 186 domain rows
  and 99 captured observations from four stock cases. The native
  campaigns compare one million inputs apiece for six parser entries.
  Further runs cover a million receiver operations, a million float
  rows compared by bits, a million projected trees against a Rust
  model and a million control inputs. See research.md for which parts
  use extracted Rust and which use models. The additional command
  round trip checked four pending and 13 resolved payloads.
* All 22 targeted mutations failed K assertions. All 400 sampled
  mutations were rejected. Six updated or new implementations were
  sampled again. The four unchanged sweeps retain their earlier pin.
* The median of seven paired samples of 196,000 gesture calls was
  18.13 ms for Rust and 38.20 ms for K. Combined peak RSS was
  10,752 KiB. See oracle/baseline.txt for the raw measurements.
* Lean verification recorded 859 approved and 660 residual sites on
  each target. Runtime checks remain at the residual sites.
* The supplemental range plan passed against stock and the integrated
  engine. All 28 bypass probes passed their controls and rejected the
  forced answers. They demonstrate dependence on the selected K calls.
* The native library passed 81 tests including all five assigned cases.
  The additional native targets passed 45 and failed one. The default
  targets outside contract passed 248 with six ignored. The dependent
  exact-engine-worker passed all 41 tests. These configurations overlap.
* Repository checks passed 22 tests and verified 2,305 references in
  337 LLP documents with zero errors and zero unchecked references.

## Stock failures

The default contract target cannot initialize Links without clipboard
in core-link/tests/fixtures/body.expr:1. The native dialog audit at
audit_p2p3_regressions.rs:925 rejects navigationDetent and
navigationGrabber. The check requires the integrated failures to
match stock. Matching them does not establish rung 3. evidence.json
records the integrated result as `passed: false`.
