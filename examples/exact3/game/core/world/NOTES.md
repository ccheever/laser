# World observations

[observed] The four Rust cases in game/core/tests/staged.rs and 24
seeded worlds produced 2,164 ordered events. A temporary copy inserts
observers around calls to the untouched release crate. The observer
records the real panic and resumes unwinding. The original fixture still
checks the panic. Each successful commit records its entity sequence,
live count and actual Transform rows. Retained fixture bytes are compared
on regeneration. Unchanged Rust Sim checks the save and hash assertions.
The traces test the staging operations only.

[observed] First run failed `FAIL test_gc_staging_trace: pilot=Ok(0)`.
The Wasm driver localized the first difference to byte 5,535. Rust kept
0xff8d13ba in memory and wrote 0x7fc00000. The observer initially
compared these two representations. It now records both and checks each
against K separately. Added signed zero and explicit NaN payloads to
the seed. Test-only game/data codec.lsrk and types.lsrk come unchanged
from c1d03708 for gd_canonical32. The implementation uses raw u32 words.

[observed] `Surviving or invalid mutation release` reset the break count
to one. The next reservation still fit. The private test now checks the
post-release length too. All 26 edits failed after that correction.
Four three-arm tests and the Wasm replay passed. Lean approved 51/156
library sites on each target, leaving 105 runtime checks.

[inferred] This local port of the pending game/store staging operations
trades space and a linear scan for a simple bounded allocation rule.
The store group has no staged implementation in the merged snapshot.
No claim for generic game columns, hierarchy traversal, live component
loans or arbitrary hook dispatch follows from this slice. These remain
open along with the resource, scratch and dense query paths.

## Scratch

[observed] The suite's scratch filter ran nine cases, including one
content setup case. One proof attribution case was already ignored.
An additional nested-loan seed passed. The ten traces include 204
epoch advances, 405 requests, 365 returns and 15 three-way proof
checks, of which three diverged. The largest proof used 42 independent
scratch owners, exceeding the recorder's initial 32-world test limit.
The harness now reserves room for 48. A failed request retains its
prior owner. Clear and callback unwinds invalidate the epoch before retry.

[observed] K owns slot search, exclusive tickets, epoch validity, clear
accounting, fixed-capacity vector allocation, retry and the ordered proof
diagnostic. These tests compare at the loan boundary. The original Rust
games run their own clear, tick and rebuild callbacks, hash and history
creation. Keep the two test files untouched until those inputs can run
through complete K simulations. Limits 15 to 17 in WORKAROUNDS.md cover
open traits and callbacks. No K call falls through to Rust.

[observed] The expanded World check compared 3,153 ordered events per
arm. All seven native tests and both Wasm traces passed, and the 43
seeded changes each failed a test. Lean approved 88/251 production
sites per target. The remaining 163 checks still run.

## Versioned resource and hook slice

[observed] The Rust fixture macro required CARGO_PKG_NAME in the
standalone recorder. The first clock probe attempted an unavailable
Hasher.u32 method (E0599). The recorder now queries each registered
rate and dt from World directly. The three boundary tests yielded
27 ordered hook, history and release events. A separate input stream
covers 15 rates and 972 resource actions, including two dereferences
of one writer, reads held across a write request, writes while frozen,
restore and stale version handling. The real game checks cached and
uncached hashes. K compares its resource digest to the Rust encoder
and hasher, including when a value is absent. The K library also
preserves the prior freeze state across hook failure. It does not
execute arbitrary Rust trait implementations.

[observed] The initial release mutation was ambiguous in two places
(`AssertionError: ('drop', 'pool[at]-=1')`). Targeting the final
release separately from detachment made the edit unique. All 34
resource mutations failed tests. The first manual Wasm comparison
used the staging-only driver with no scratch export and returned
`TypeError: run is not a function`. Rebuilding with the matching
drivers passed all three traces. check.sh builds both from source.

## Lending

[observed] Tracing the original three callbacks captured their initial
and final Value columns. Another 36 traversals used sparse indices,
reused generations and seeded signed values. The checks cover reading
an earlier write, nearest distance over current values and a write held
across a peer read. Both native tests passed on all three builds and
Wasm agreed. All 12 lending edits failed tests. The K implementation
of the needed game/store OtherRows behavior is local to lending.lsrk.
Only Copy columns of one word participate in this port.

[observed] Across the separate group runs, 4,206 transitions and
traversals matched each arm, with 14 native tests and 89 refused
edits. The full World library approved 249/476 Lean sites per target.
The remaining 227 checks stay enabled. The next root check repeats
the whole group from one scratch directory.

[observed] The clean World run at a4758abd confirmed the separate
runs above. The receipt covers four partial sources and three test
files replayed at rung 2. A new Recorder for the dense example has
harvested 21 initial worlds, 1,912 tick hashes and six digests from
the unmodified Rust release crate. The ordinary and dense games agree.
