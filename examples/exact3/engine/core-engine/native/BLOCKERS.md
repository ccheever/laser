# Native engine group

## Pinned contract fixture

In the original Rust tree at fa6a2bcc and in the adapter tree, run

```sh
RUSTFLAGS='--cfg exact_native --cfg exact_typography' cargo test --offline --locked -p exact-core-engine --test contract
```

The original command and the adapter package run both exit 101.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`

For more information about this error, try `rustc --explain E0063`.
error: could not compile `exact-core-engine` (test "contract") due to 1 previous error
```

The contract test includes the external fixture directly. The pin needs
a matching fixture from its owner before the unmodified suite can pass.
The adapter harness also runs an independent diagnostic with the pin's
own core-link generator in scratch. That result cannot qualify for rung 3.

## Integration scope

The projection owner must lend a live property reader and native side
storage for a complete K engine. The native group operates on checked
slices. Its test bridge stores the typed Rust values behind the K index
and materializes rows in the foreign scene. Those responsibilities
keep native.rs partial. See native/NOTES.md in the group for the layout.

## Friction

* Cross-file loans of records and edit slices required building a single
  source and normalizing indentation in scratch. The generated adapter
  uses e.g. `ce_dialog_entry(a: Slice[u32],pool: Slice[u8],links: u32,edit entry: Slice[u32]) -> u32`.
  I wanted to import a function taking a typed borrowed row and returning
  a typed result on native and Wasm, with no positional unpacking.
* Reusing a text pool requires explicit handles and overflow checks.
  I wrote `pool.tail(h+4).take(pool.read_u32_le(h))` after checking
  the descriptor. I wanted a checked view transferable between helper
  calls without repeating the range calculation.
* Linking Wasm initially required a versioned wasm-ld in PATH.
  check.sh creates a scratch symlink to the toolchain's rust-lld.
  No compiler patch or local tool installation is needed.

These are authoring and tooling costs. No open K compiler failure was
needed to explain the integration failure.

The combined assembly rejected a two-space function after tab-indented
sources with `K line 3481: mixed indentation. Use one tab or two spaces
per level throughout the file`. The native join now uses five tab-indented
location excerpts. I wanted the compiler to accept each dependency's
own indentation. The lead's older common.lsrk still conflates a short
output with absence. See NOTES.md for the coordinated schema update.

## Rust oracle target

With the same flags, `cargo test --offline --locked -p exact-core-engine --test oracle`
on the reference exits 101. The regenerated fixture diagnostic on
the adapter has the same failures. Exact3 semantics expects Lean
4.36.0 and calls lake. Neither PATH nor the default elan path supplies
it. The lane forbids installing tools. The other three tests panic in
semantics/difftest/src/mirror.rs:176 while inserting into the empty
root vector. The pin and the adapter give identical indices.

```text
failures:

---- oracle::a_direct_action_matches_lean_after_commit_and_after_refusal stdout ----

thread 'oracle::a_direct_action_matches_lean_after_commit_and_after_refusal' (4135799) panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 278848) should be <= len (is 0)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch stdout ----

thread 'oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch' (4135816) panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:392:10:
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"

---- oracle::programs_match_ledger stdout ----

thread '<unnamed>' (4135824) panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 3670016) should be <= len (is 0)

thread 'oracle::programs_match_ledger' (4135823) panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:761:10:
called `Result::unwrap()` on an `Err` value: Any { .. }

---- oracle::seeded_observation stdout ----

thread 'oracle::seeded_observation' (4135952) panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 1094713344) should be <= len (is 0)

---- oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns stdout ----

thread 'oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns' (4135959) panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:392:10:
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"


failures:
    oracle::a_direct_action_matches_lean_after_commit_and_after_refusal
    oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch
    oracle::programs_match_ledger
    oracle::seeded_observation
    oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns

test result: FAILED. 10 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.46s
```

## Combined source

The native group and the lead's paint and engine sources compile together.
Across all landed groups at 95645d51d, laser verify --target=native64
--lean reports the same 32 distinct messages with or without native.
No other group was edited. The independent failures were

```text
argument `rows` of `ce_valid`: expected `Slice[u64]`, found `Slice[u8]`
unknown K function `base_fnv64`
unknown K function `base_sha256`
unknown K function `ce_byte`
unknown K function `ce_chain`
unknown K function `ce_constraint`
unknown K function `ce_debug_string`
unknown K function `ce_put`
unknown K function `ce_uint`
unknown K function `ce_untyped`
unknown K function `ce_writer`
unknown K function `ea_check_construction`
unknown K function `ea_reading`
unknown K function `route_hinge`
unknown identifier `CE_BAD`
unknown identifier `CE_SPACE`
unknown identifier `CE_UNCHANGED`
unknown identifier `EA_ACCEPTED`
unknown identifier `EA_APP_REFUSED`
unknown identifier `EA_COMMIT_REFUSED`
unknown identifier `EA_DELAYED`
unknown identifier `EA_DROPPED`
unknown identifier `EA_ENDED`
unknown identifier `EA_OUT_OF_ORDER`
unknown identifier `EA_OWNER_GONE`
unknown identifier `EA_QUEUED`
unknown identifier `EA_QUEUE_FULL`
unknown identifier `EA_REPLY_REFUSED`
unknown identifier `EA_WRONG_SESSION`
unknown type `CeWriter`
unknown type `EaConstruction`
unknown type `EaReplyEpoch`
```
