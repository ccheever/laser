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

The live reader, scene storage and carried effects belong to other
groups. K in native owns the retained payloads, edits and action order.
The adapter lends primitive buffers, transfers scene records and calls
the surrounding engine. No line in the 1,439-line native.rs remains
blocked by a K capability. The unmodified package gate affects all
2,317 assigned lines. The fixture and oracle failures occur in Rust
before the adapter is installed. No K file would reproduce E0063.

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

### Nested replay loop on Wasm

The navigation child-order check for native.rs initially gathered and
compared children inside a single per-row loop. I wanted to use
`for j in 0..<n: previous[j]=r[e[r[i+5]+j]]` and compare the resolved
offsets in the same function. The full test build reported

```text
error: wasm32 Lean certify gate failed (2376/4166 sites Lean-certified)
```

The [reduced case](repro/child_order.lsrk) uses the actual packet and
storage functions. Run these commands in the group directory with the
check environment. The negative case is separate from both builds.

```sh
export TMPDIR="$CARGO_TARGET_DIR/native"
mkdir -p "$TMPDIR"
PYTHONPATH=oracle python3 -B - <<'PYTHON'
from join import P,join,os
files = 'vendor/base/text vendor/schema/types vendor/schema/common ../types packet retained payload repro/child_order'
(P(os.environ['TMPDIR'])/'child_order.lsrk').write_text(join(files.split()))
PYTHON
"$LASER" verify "$TMPDIR/child_order.lsrk" --target=wasm32 --lean
```

```text
child_order.ce_native_order_repro (function 50), declared on K line 1128: Lean cutpoint check failed. Function not proved.
```

Passing start and length into ce_native_check_children and checking the
result with ce_native_check_order works on both targets. This holds
back zero lines. See oracle/payload_tests.lsrk for the passing form.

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
The separate fields join passes too. Across the landed groups at d45a2a5d3,
`laser verify --target=native64 --lean --json` reports the same 41 distinct
diagnostics with and without native. I compared the sets of message
strings after assembling both manifests with the lead's combined.py.
No other group was edited.

```text
argument `id` of `ce_lower`: expected `u64`, found `MutSlice[u64]`
argument `rows` of `ce_lower`: expected `Slice[u64]`, found `Slice[u8]`
integer literal 9223372036854775808 does not fit `u32`
named argument `s:` does not match parameter `rows` of `ce_lower` (possible swapped arguments!)
named argument `steps:` does not match parameter `id` of `ce_lower` (possible swapped arguments!)
parameter mode mismatch for `id` of `ce_lower`: passed `InOut`, expected `In`
unknown K function `base_floor`
unknown K function `base_fnv64`
unknown K function `base_quote`
unknown K function `base_round`
unknown K function `base_sha256`
unknown K function `ce_instruction`
unknown K function `md_blocks`
unknown K function `md_figures`
unknown K function `md_flatten`
unknown K function `md_init`
unknown K function `md_style`
unknown K function `num_format`
unknown K function `num_parse_f64`
unknown K function `pa_bool`
unknown K function `pa_byte`
unknown K function `pa_eq`
unknown K function `pa_field`
unknown K function `pa_find`
unknown K function `pa_number`
unknown K function `pa_string`
unknown K function `pa_value_bytes`
unknown K function `pa_word`
unknown K function `pa_zero`
unknown K function `sc_image_edges`
unknown K function `sc_unpack`
unknown K function `scene_effect_wire`
unknown K function `scene_finite`
unknown K function `scene_put32`
unknown K function `stdlib_iso_day`
unknown identifier `MD_ERR`
unknown identifier `MD_NP`
unknown identifier `MD_PIECE`
unknown identifier `MD_PS`
unknown identifier `PA_FULL`
unknown identifier `STDLIB_INVALID`
```
