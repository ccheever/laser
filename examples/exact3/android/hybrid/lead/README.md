# Android field projection and editing

This group owns the two paths in [coverage.csv](coverage.csv). The public
types come from the frozen [hybrid declarations](../types.lsrk). All calls
are synchronous. Owners supply initialized, nonoverlapping storage and
release it after use. No K call retains a pointer.

| Rust in src/fields.rs | K | Owner |
|---|---|---|
| CAP_MASK | AH_CAP_MASK | traits constant |
| KEYBOARD_SHIFT | AH_KEYBOARD_SHIFT | traits constant |
| KEYBOARD_MASK | AH_KEYBOARD_MASK | traits constant |
| RETURNKEY_SHIFT | AH_RETURNKEY_SHIFT | traits constant |
| RETURNKEY_MASK | AH_RETURNKEY_MASK | traits constant |
| CONTENT_SHIFT | AH_CONTENT_SHIFT | traits constant |
| CONTENT_MASK | AH_CONTENT_MASK | traits constant |
| CORRECTION_OFF_BIT | AH_CORRECTION_OFF_BIT | traits constant |
| SPELLING_OFF_BIT | AH_SPELLING_OFF_BIT | traits constant |
| SECURE_BIT | AH_SECURE_BIT | traits constant |
| PLACEHOLDER_COLOURED_BIT | AH_PLACEHOLDER_COLOURED_BIT | traits constant |
| DecodedFieldHints | AhDecodedFieldHints | caller value, nine u32 words in Rust field order |
| pack_traits | ah_fields_pack_traits | K masks and combines the scalar result |
| unpack_traits | ah_fields_unpack_traits | K fills all nine words or returns false |
| encode_field_hints | ah_fields_encode_field_hints | K looks up the row, selects the colour and writes the frame suffix |
| decode_utf16_strict | ah_fields_decode_utf16_strict | K validates little-endian pairs and writes a UTF-8 prefix |
| FieldReconcileState | AhFieldReconcileState | field owns eight u64 header words and four UTF-8 stores |
| on_user_type | ah_fields_reconcile op 1 | K replaces live text, deduplicates and charges posts |
| on_engine_text | ah_fields_reconcile op 2 | K cancels, replaces or publishes a held revision |
| on_post_complete | ah_fields_reconcile op 3 | K retires one post, sets queued and checks for release |
| on_composition_ended | ah_fields_reconcile op 4 | K clears composing and checks for release |

The snapshot owner lends rows sorted by unique node ID. Each row has
eleven u32 words in this order, node, capitalization, keyboard, returnkey,
content, correction_off, spelling_off, secure, coloured, light and dark.
The frame owner appends the returned one or nine bytes. Delta owns the
RGBA rotation. Rust provides the scene table and session outside this
module. The adapter converts between Rust containers and K loans.

A zeroed header starts an empty field. The first four words give the
used byte lengths of live, dispatched, applied and pending text. The
remaining words give pending presence, post count, composing and queued.
The IME sets composing. K returns 0 or 1 for an accepted transition.
A missing pending value has length zero. A present value may be empty.
The portable API preserves prior storage on short output (-1), invalid
input (-2) and post overflow (-3). Retry after supplying adequate storage.
Discard unpublished work on a trap.

## Measurement rule

Run `./check.sh bench` for one warmup and nine alternating pairs of
one million pack calls. Compare checksums, elapsed nanoseconds and
allocated bytes per batch. Report medians and keep raw pairs. This
measures the scalar ABI including its call overhead on a shared host.

## Segmented calls

The segmented interface in storage/windows.lsrk lets the adapter lend
parts of an arbitrarily long Rust value. ah_fields_utf16_window keeps a
possible high surrogate with the next unit. ah_fields_differences folds
three unequal bits over corresponding byte windows of validated Rust
strings. ah_fields_dispatch consumes those bits and the last four header
words. It runs ah_fields_reconcile and writes four source indices into
the leading words. Indices 0 through 3 identify the previous strings in
header order and 4 identifies the input. Supply the usize ceiling and
the Rust overflow-check setting. Status 2 requests an overflow panic
after publication. These calls use the same four operation numbers.
The Rust record and its strings remain caller storage. Rust supplies
the backing allocations and materializes K's chosen values.

## Reproduction

In a Laser checkout, supply LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR. Use the pinned Rust
toolchain. The lane environment supplies these settings and the check
can locate Rust from LANE_ROOT when RUST_TREE is unset. Run from this
directory or invoke check.sh by path.

| Command | Result |
|---|---|
| `./check.sh` | Refresh evidence.json after offline locked Cargo checks, both Lean builds, replay, integration and mutations |
| `./check.sh build` | Build native and wasm32 without needing Exact3 sources |
| `./check.sh replay` | Replay the fixed field vectors and segmented interface without Rust sources |
| `./check.sh audit` | Run a fresh sample of up to 40 mechanical edits per K file in scratch |
| `./check.sh bench` | Print paired pack samples and save bench.tsv in the printed run directory |

The regular check verifies stored mechanical edits against the source
and survivor ledger. It compares compiler and input fingerprints before
using the full archive. A changed input triggers a fresh bounded sample
with two workers. Its survivors must each have a recorded explanation.
The evidence distinguishes the archive from a new sample.
Directed faults run every time. The integration control substitutes
the stock body for each adapter method singly, in a separate build.
Only that control contains Rust field implementations. Two additional
faults return early from the UTF-16 window selector and the streaming
text comparison. The check matches the list of guarded functions to
all generated K calls in the adapter. Rust pack and
unpack are callable at run time in the adapter. Their original const
evaluation is unavailable across the ABI. The eleven scalar constants
are copied from K when assembling the scratch module.

The 287 lines of release K are separate from the scaffolding. The Rust
oracle has 846 lines across harvest.rs, capture.rs, boundaries.rs and
compare.rs. The adapter has 196 Rust lines plus 13 lines of Cargo build
glue. Local replay uses 393 lines of test K and 79 of JavaScript. The
five local Python drivers total 691 lines and share the parent group's
workspace, archive composition, suite runner and mutation definitions.
All these counts exclude generated code. No test fixture is linked into
the release library.
