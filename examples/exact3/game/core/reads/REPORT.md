# Game core reads report

The reads group covers the six assigned Rust files and 1,569 lines.
The five K sources in join implement the 426-line read.rs contract in
448 lines. This is an experimental group port. The remaining core
subsystems and the dependent game stay in place.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3, source complete | 1 | 426 |
| 3, tests replayed | 5 | 1,143 |
| 0, 1, 2 or 4 | 0 | 0 |

## Verification

The full check used compiler 2f0700f0, Exact3 fa6a2bcc and rustc 1.100.1.
See evidence.json for the full pins, commands and vector hashes.

- The native64 and wasm32 builds each passed Lean with 186 of 313 sites
  approved and 127 runtime checks retained. The combined core build also
  passed on both targets with 4,870 of 8,962 sites approved.
- All 35 tests agreed across optimized native code, forced checks with
  sanitizers, and Pilot. The Wasm replay matched the same 252 clock
  comparisons and 537 recorder snapshots. The tests rejected all 90 mutations.
- The K-backed Rust interface passed 887 active core tests with 19 ignored
  by default, plus 16 Drift tests. The 24 active assigned cases matched
  the reference transcript. Both assigned ignored measurements passed
  separately in release, covering all 26 assigned tests.
- The repository check passed all 22 caps regressions, issue formatting
  and LLP references.

## Boundary and limits

The adapter changes only read.rs in a scratch game tree. K determines
observation order, scope routing, mask and list updates, capacity and
refusal, wake selection and abort. The adapter supplies the existing
Rust frame storage and guard types and pins lifetime tokens. World, store,
resources, tree and frames remain separate providers. Standalone K has
the World allocator, Transform specialization and Tree dependency bits.
The other typed loans
in the integrated run come from the Rust providers. No complete standalone
K game or production performance parity is claimed.

There is no unresolved blocker for the assigned read contract. The
ordered join works around the shared record layout limit. The current
140-source join includes the Tree correction for Pose's return type. The
installed Bun pin resolved the suite registration failure. The first
spill mutation that survived prompted an exact-capacity test. See
research.md for measurements, weak evidence and failure output.

## Measurements and handoff

The nine paired clock rounds used 420,000 calls per arm and peaked at
2,304 KiB combined. They varied too much to estimate overhead. The
64,000-scope rerun missed the 7.68 ms target on both release binaries.
Direct runs measured 34.93 ms and 723,288 KiB peak RSS with K and
63.64 ms and 721,480 KiB with stock Rust. At 512,000 entities the
marks measurement took 18.07 ms with K and 8.27 ms with stock Rust.
Both met the rest and unread targets. These observations warrant a
repeat on an isolated machine before drawing performance conclusions.

The group is ready for the lead's aggregate ledger. The manifest uses
the existing provider declarations and requests no shared type changes.
Independent rung 4 review remains with the coordinator.
