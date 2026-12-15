# Grid controls

The grid check replays Rust loop observations from all eight modules,
then compares 4,538 ordered entries in the native adapter. Entries
include a direct repeat of the 448 rounding controls so their typed
rounding fields are checked separately from the enclosing list. Rust
still holds the property tables and labels in several families. The
coverage table distinguishes the K selectors from complete K trees.

| Tag | K constructor | Trees |
|---|---|---:|
| 0 | Block constraints, track types and nesting | 40 |
| 1 | Single-track minima and longer spans | 42 |
| 2 | Sparse and dense stretch with optional fixed tracks | 300 |

The first two track counts have 42 dense cases each. Each larger count
adds 12 dense cases and 30 dense/sparse pairs. The inverse mapping
selects count, free space, direction and fixed-track policy before the
builder inserts tracks. Every third track starting at the second is
fixed when requested. Sparse placement keeps the first track and the
last two. Even a 48-track dense case is compared at exact output size
and one word short.

The rectangle-only seed is a separate geometric calculation. The K
implementation chooses content, padding or named area, then rounds
signed halves toward zero in raw layout units. It respects the grid
direction and suppresses a negative offset for safe alignment. The
recorder calls the original helper on the 448 rounding controls with
varying positions and sizes, including negative free space. The offline
test also uses actual frame readings. Only the six flag fields and
two rectangles cross the ABI for this calculation.

The negative trials cover all 31 streams and three constructors.
The tests for terminal bounds call disjoint functions in the same
mutated library and require failure of every affected test. Tree,
track and alignment mutations are applied one at a time. The original
pinned live browser and debug-only solver seeds are outside the
standalone release run. Use `./grid/check.sh` at the corpus root.
