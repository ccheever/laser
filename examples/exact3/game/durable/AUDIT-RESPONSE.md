# Audit response for game/durable

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F2 and F3. Inputs and mutations

The README distinguishes the game Store from the byte-store interface.
test_gdur_name_edges checks 64 bytes and the backtick and colon gaps.
test_gdur_targeted_seeds checks CommitButError before and at its target,
then exercises a page write under DoneAtWrite. test_gdur_max_quota
checks all 20 digits. The added mutations fail in the three-arm test,
including the length mutation formerly caught only by names.sh.

## F4 and F5. Native storage and limits

gdur_plan sizes native writes and copies before conversion to u32.
SapiBacking allocates and releases the K arena. Rust owns the handle
and public result copies. Clone and reopen copy bytes through K.
test_gdur_capacity_edges checks exact fit and overflow arithmetically,
then tests a failed replacement, call count and required read length
on a small store. A conservative reservation can refuse earlier
than Rust. Wasm uses caller storage. No physical 4 GiB run is claimed.

## F8. Inventory and run time

The sources have 226 and 14 lines and the 105-line test is replayed.
The Rust table is a constant. K produces its entries and gdur_code_index
now calls K at runtime for code selection. The adapter comparison runs
all debug frames through the public methods. Native and Wasm also
replay the release subset with the debug seeds omitted. K retains the
seed controls in both builds. F1 and F7 concern the files and API crates.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 15 tests on all three K arms,
21 refused mutations, 46 integration passes and 0 ignored.
Both targets passed Lean verification and both Wasm traces ran.
