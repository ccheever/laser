# Engine input port

All seven assigned paths reach rung 2. gesture_commit.rs is complete:
every decision the audit found in the adapter (F1) is now K's. Five
production files remain partial. The stock contract and native
format-7 failures block rung 3, and the partial files still need live
engine operations. AUDIT-RESPONSE.md answers each audit finding.

The lead's shared CeCoveredSlots now holds PublicationState.covered_headers.
input_scroll.lsrk imports it from ../shared/covered_slots.lsrk. K
decides the scroll erase, the publication replace and its "changed"
test, and the reset. The adapter converts SlotIds and returns K's
answer. input_scroll.rs stays `partial`: the reader ancestor walk,
Session window measurement after reach actions and Value conversion
are still Rust, and their seams are open. No row was raised in this
pass.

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
sizes of the partial files. The group has 1,984 production K lines,
including shared input records and excluding vendored sources.

## Shared state on compiler 3214567e

| Rust path | New K ownership | Remaining transfer |
| --- | --- | --- |
| input.rs | Dialog routing, native decisions, publication and projection handles, shown queue order, frozen dialog prefix, turn handles and command drain | Session dispatch, mutable Turn payloads, Snapshot application, route and window effects |
| submit.rs | CeReceiver capture and refused revisions, sorted CeComposition rows, text spans, retained bytes and release latch | ReplyEpoch authority, live mounts and table publication |
| input_scroll.rs | Covered header membership through the lead's CeCoveredSlots (scroll erase, publication replace and its changed test, reset), covered cache, generation-qualified ancestor matches and turn indices | Reader ancestor walk, Session measurements after reach actions and Value conversion |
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
  passed 195 K tests. A separate tree without Rust sources or RUST_TREE
  reproduced the source hash and the same tests.
* The Rust harness reproduced 196 gesture vectors, 186 domain rows
  and 99 captured observations from four stock cases. Real gesture slices on either side of the 32-bit
  length boundary and at the boundary gave six matching refusals. The native
  campaigns compare one million inputs apiece for six parser entries.
  Further runs cover a million receiver operations, a million float
  rows compared by bits except NaN results compared by class, a million projected trees against a Rust
  model, a million control inputs and a million covered-header steps
  against a BTreeSet model. See research.md for which parts
  use extracted Rust and which use models. The additional command
  round trip checked four pending and 13 resolved payloads.
* All 35 targeted mutations failed K assertions. The check reran all
  400 sampled faults live through kmutate, 40 per implementation: 388
  failed a completed K test and 12 were refused by the compiler. The
  only compile refusals allowed are a `..<=` loop token and the removal
  of the only call of a function parameter (LSR0105). input.lsrk and input_scroll.lsrk
  were sampled again on 3214567e because their text changed.
  Unchanged manifests keep the pin they were drawn under.
* The median of seven paired samples of 196,000 gesture calls was
  30.22 ms for Rust and 75.74 ms for K. Combined peak RSS was
  10,752 KiB. See oracle/baseline.txt for the raw measurements.
* Lean verification recorded 907 approved and 680 residual sites on
  each target. Runtime checks remain at the residual sites.
* Rung 3 controls are generated from the binding file. Each of its 188
  generated K entries gets a hook. A traced run of 28 engine and worker
  test binaries finds 122 entries reached. Forcing each of them to zero
  or one without calling K fails a reaching test, so 122 of 122 were
  refused. Five of those needed new probes (oracle/control_probe.rs),
  which pass on stock first. 14 adapter call sites are reached by no
  engine test and are listed in evidence.json. Separately, 135 Wasm
  early-return substitutions failed the K replay.
* The native library passed 81 tests including all five assigned cases.
  The six native-only targets passed 68 and failed two, the same two
  as stock. The default
  targets outside contract passed 248 with six ignored. The dependent
  exact-engine-worker passed all 41 tests. These configurations overlap.
* Repository checks passed 22 tests and verified 2,475 references in
  337 LLP documents with zero errors and zero unchecked references.

## Stock failures

The default contract target cannot initialize Links without clipboard
in core-link/tests/fixtures/body.expr:1. The native dialog audit at
audit_p2p3_regressions.rs:925 rejects navigationDetent and
navigationGrabber, and native_views.rs:260 rejects handlers.event.error.
Both come from the pinned contract compiler. The check requires the integrated failures to
match stock. Matching them does not establish rung 3. evidence.json
records the integrated result as `passed: false`.
