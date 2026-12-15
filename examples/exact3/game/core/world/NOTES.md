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
