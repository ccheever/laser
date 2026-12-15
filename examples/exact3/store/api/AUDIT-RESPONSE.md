# Audit response for store/api

The independent run found no wrong answer. The additional cases
guard behaviors that its mutations changed without failing a check.

## F2 and F4. Interface and ownership

The single source store.lsrk defines SapiRequest, read projection,
admission and all operation tags. Memory dispatches those same commands.
The README defines word, buffer and callback lifetimes. K consumers
choose a provider at composition time. Rust keeps its own traits and
the blanket forwarding needed by Rust callers. Complete here means K
implements the protocol and executable behavior. There is no dynamic
trait mechanism in K.

The [vendoring instructions](README.md#for-lanes-that-vendor-this)
identify the earlier API files and the symbol changes. SQLite,
conformance and web retain their upstream snapshots until their
owners adopt the published file. With `store.lsrk` substituted in
scratch, all three consumer joins and the conformance fixture passed
native builds and Wasm verification with Lean. Those checks used the
sources at a4758abd and are separate from the crate's evidence.

The test `test_sapi_provider_contract` checks the read projection and both
admission phases. `sapi_plan` caps batch storage.
SapiBacking owns the arena through construction and reads. Rust freezes a
shared handle to the result. test_sapi_owner_sizes covers the exact
reservation, cap and lengths beyond u32. The full_trace_through_adapter
test exercises public operations against the original Rust bytes.

## F3, F5 and F7. Boundaries

test_sapi_scalar_edges covers the surrogate gap, overlong three- and
four-byte forms, the last legal scalar and the first illegal one.
The mutation list changes all four limits. The three-arm large-copy
test sends 4,194,297 bytes through the actual writer over four full
chunks and a tail. It checks the start, middle and end of each copy.
The large-copy mutation truncates copies to a 16-bit count and fails
that test. The compiler limits fixed byte arrays to 1 MiB. The compressed fixture
still checks the logical 4 MiB charge. Only the native, Wasm and Rust
integration runs exercise one contiguous allocation of that size.

## F8. Inventory

The source has 320 lines and the 50-line batch test is replayed.
The portable status space retains the native-only variants. F1 and
the prefix collision are covered in store/files.

## F6. Reproduction

The entry script resolves its own checkout and reads tool, tree and
output settings from the environment. The K-only run reads committed
vectors. The full run regenerates and compares them before integration.
The shared scripts use portable sed output and wait4 peak RSS. Native
and Wasm counts come from separate replays. Missing wasm-ld on Linux
is recorded as a skip. New evidence stays under CARGO_TARGET_DIR.
The measured run was on macOS arm64. Linux was not rerun here.

[Evidence](evidence.json) records 9 tests on all three K arms,
20 refused mutations, 7 integration passes and 0 ignored.
Both targets passed Lean verification and both Wasm traces ran.
