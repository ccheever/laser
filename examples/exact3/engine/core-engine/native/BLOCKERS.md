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

* The initial cross-file loans of records and slices required a single
  source and normalizing indentation in scratch. The generated adapter
  uses e.g. `ce_dialog_entry(a: Slice[u32],pool: Slice[u8],links: u32,edit entry: Slice[u32]) -> u32`.
  I wanted to import a function taking a typed borrowed row and returning
  a typed result on native and Wasm, with no positional unpacking.
  Update 3 supports record arguments and results. The group still joins
  its private helpers and vendor calls for the lead assembly.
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
own indentation. The lead now supplies distinct short-write and absence
results. The provisional declaration is gone.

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
child_order.ce_native_order_repro (function 59), declared on K line 1184: Lean cutpoint check failed. Function not proved. See loops on K lines 1193, 1197, 1203.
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

thread 'oracle::a_direct_action_matches_lean_after_commit_and_after_refusal' panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 278848) should be <= len (is 0)
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch stdout ----

thread 'oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch' panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:392:10:
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"

---- oracle::programs_match_ledger stdout ----

thread '<unnamed>' panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 3670016) should be <= len (is 0)

thread 'oracle::programs_match_ledger' panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:761:10:
called `Result::unwrap()` on an `Err` value: Any { .. }

---- oracle::seeded_observation stdout ----

thread 'oracle::seeded_observation' panicked at semantics/difftest/src/mirror.rs:176:35:
insertion index (is 1094713344) should be <= len (is 0)

---- oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns stdout ----

thread 'oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns' panicked at engine/core-engine/tests/../../core-difftest/tests/subject.rs:392:10:
called `Result::unwrap()` on an `Err` value: "lake build: No such file or directory (os error 2) (is Lean installed? see semantics/README.md)"


failures:
    oracle::a_direct_action_matches_lean_after_commit_and_after_refusal
    oracle::native_field_handlers_and_missing_handlers_match_lean_dispatch
    oracle::programs_match_ledger
    oracle::seeded_observation
    oracle::switching_arms_reordering_and_repeating_keys_match_lean_turns

test result: FAILED. 10 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out; finished in 19.47s
```

## Combined source

The earlier shared assembly errors have cleared. At aa1a78cb3 the
lead's combined.assemble selected 98 files including the native group.
The 19,250-line assembly passed laser check with zero diagnostics.
Native64 Lean verification approved 6,684 of 14,062 sites and retained
7,378 runtime checks.
See AUDIT-RESPONSE.md for the cross-group coverage and schema changes.

## Packet limit and downstream copies

The transfer adapter reports a capacity error when its length-prefixed
input pool exceeds the u32 range. The unit test checks sizes at and
past that boundary without allocating four GiB. A multi-gigabyte
end-to-end comparison remains untested. The loan includes framing
overhead that the Rust output string does not include.

The older copies in engine/origin and explore-engine are outside this
group's edit scope. NOTES.md lists the three files each owner needs to
refresh together. At 0b618a2e6 host/linux has the removed-child fix.

## Worker shutdown timeout on compiler Update 3

The unmodified dependent command `cargo test --offline --locked -p exact-engine-worker`
hit the same intermittent failure noted by the lead at 9a723f226. It
returned exit 101. The original test uses a five-millisecond receive
timeout. I repeated the same command after fixture restoration without
changing the library, test or timeout. All 41 passed on the repeat.
The initial failure is shown below. The historical retry in
worker-repeat.json identifies its original compiler pin.

```text
failures:

---- tests::shutdown::queued_payload_destruction_leaves_terminal_mailbox_readable stdout ----

thread 'tests::shutdown::queued_payload_destruction_leaves_terminal_mailbox_readable' panicked at engine/worker/src/tests/shutdown.rs:96:41:
mailbox read waits for a queued destructor: Timeout


failures:
    tests::shutdown::queued_payload_destruction_leaves_terminal_mailbox_readable

test result: FAILED. 40 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.26s
```
