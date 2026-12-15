# Response to the game/input audit

The audit found three incorrect seeded results, a partially committed
pulse, missing mutation coverage, nonportable checks and Rust adapter
shortcuts. The reference stays at Exact3 fa6a2bcc. The repairs use
Laser dc92ac9b. Rung 4 remains with the coordinator.

## Reproduction

Commit 6428736f added [Rust probes](oracle/validation.rs) before changing
the K implementation. The recorder now carries the binding seed into
the hub. It also catches the last-tick panic from Rust raw_into and
records the message and output count. The initial 39 new traces plus
nine existing tests gave 41/48 in the three-arm run. Five traces returned
false and two trapped. The exact IDs and diagnostics are in
[research.md](research.md). The same recorded data drives the repaired
implementation. [The manifest](oracle/manifest.json) maps the probes
to trace IDs.

## F1 through F4

| Finding | Implementation | Regression checks |
|---|---|---|
| F1. Duplicate channels | index.lsrk orders equal channels by target name, preserving row order within a target, then uses the last equal pair. Latching and let_go inspect all applicable duplicates. | Trace 174 selects c and latches through a different duplicate. Traces 176 and 178 put GamepadR2 on opposite sides of GamepadTriggers in target order. Mutations 43, 46 and 47. |
| F2. RebindAll | gi_changed excludes the unlisted key sentinel before testing the seed. Reassignment still releases unlisted keys. | Trace 210 keeps Fo down across the Space to Enter rebind. Mutation 42 reverses the guards. |
| F3. RebindKeepsKind | Section 8 stores a target ordinal and a separate bit identifying the held list. Migration preserves that bit. Emission removes only the entry of the current kind. | Traces 196 and 198 cover both kind changes, holding, subsequent input and removal. The axis-to-action case retains the zero axis after Released. Mutation 45 drops the list bit. |
| F4. Last-tick pulse | gi_pulse computes the candidate without writes. A pulse requiring another tick at u64::MAX returns GI_OVERFLOW (3) before either event or any owner change. The adapter raises the message returned by K. | Traces 201 and 203 test motion and wheel travel at MAX-1 and MAX. Trace 205 covers suppression and a missing binding. Mutation 36 allows wrapping. test_gi_atomic_pulse checks every word of an owner with pending events and a previous error and retries. oracle/surface.rs checks that an existing output vector is untouched on both sides. |

Rust sets last_tick before calling relative in hub.rs. Its overflow
panic precedes both event pushes. The coordinator requested that K
commit nothing, so the direct K refusal preserves even the old clock,
device preference, visit counter and previous diagnostic. The Rust
oracle compares the panic text and event output. The byte-for-byte
state guarantee is a separate K test.

## F5. Mutations

[The runner](oracle/mutate.py) keeps the original 33 substitutions.
It requires the intended test to return false in Pilot and both native
arms. A failed compilation, driver error or trap cannot count as a
refusal. The added substitutions are numbered from 33.

| Audit change | Check | Mutation |
|---|---|---:|
| A1. Maximum control name | Trace 180 uses 128 bytes, with 127 and 129 in adjacent traces | 33 |
| A4. Sixth axis | Trace 209 reads all six axes after removing a trigger binding | 34 |
| A5. NBSP | Trace 184, plus the other Unicode space classes in 183–192 | 35 |
| A6. Wrap the second tick | Trace 201 bypasses the new refusal and wraps the addition in the mutant | 36 |
| A7. Orphan Move | Trace 199 checks output and contact absence | 37 |
| A8. Dead zone equality | test_gi_shape_boundary distinguishes positive and negative zero inside gi_shape before the public result masks the difference | 38 |
| A10. Prompt tie | Trace 207 checks the first control at equal rank | 39 |
| A11. Equal sort keys | Trace 193 checks source order for two scales on one seeded axis | 40 |
| A12. Carriage return | Trace 182 uses CR inside a line and CRLF at its end | 41 |
| A13 and A14 | F2 and F1 above. The previous A14 change was the correction. The new mutant restores early return | 42, 43 |
| A16. Negative zero | Trace 194 passes a literal config to bind_axis without normalization | 44 |

The audit already found A2, A3, A9, A15, C1 and C2 refused. The new
gate retains those original inputs. Mutations 48–53 cover seeded
delivery, WASD, borrowed key names, device bounds, default config and
row handles. gi_label now returns the absent sentinel for malformed
handles.

## F6. Reproduction and timing

All commands locate the crate from the script file. [The environment
setup](oracle/env.sh) uses caller-supplied paths. The Rust toolchain
linker stays ahead of the SDK-incompatible default for integration.
LLVM ar is preferred when installed. The two base files come unchanged
from snapshot 002. Their earlier tests remain in tests/base.lsrk. The
control tables are checked-in K. The build subcommand never reads
Exact3 source when RUST_TREE is unset.

The full gate compares the committed manifest, digest metadata and
decompressed vector snapshot against regenerated bytes. Each mutation
uses a designated trace or private test, while the unmodified build
runs the entire suite. The adapter uses a fresh source overlay.

The benchmark driver uses wait4 for each process, normalizing Darwin
bytes to KiB. A Linux child-process smoke test checked stdout, status
and RSS. No further timing campaign was run. A macOS rerun remains
unverified here.

## F7. Runtime ownership and the missing seed

The generator copies Rust type declarations and emits ABI translations.
It obtains AXIS_STEP, POINTER_MOTION and Control::ALL from K constants.
Devices, Control::kind and as_str, Composite::wasd, AxisConfig::default
and row enumeration use runtime K calls. The adapter borrows a Rust
string or a static spelling selected by K. It supplies loans, grows
backing storage, mirrors bindings for a borrowed result and uses a copy
for holding. The simulation and Data derives remain Rust. WASD is a
runtime call in the test adapter, so Rust const evaluation of this
helper is outside the adapter's coverage.

gi_delivery_args now implements exact_input_seed_refusal for E0400,
E0401 and E0402. The three [delivery probes](oracle/delivery.rs) run
against stock and adapter with the seed off and on. The original
conditional delivery test runs unchanged. [Surface probes](oracle/surface.rs)
also exercise the runtime wrappers and constants. The separate
Fragment fault still has its own tests. No dynamic eq_at calls were
introduced.

## Evidence for re-audit

[The clean rerun](evidence.json) used an export of 7b10c830 on Linux
x86-64 with empty output directories. The native three-arm run and
Wasm each passed 225/225. All 54 mutations were refused. Stock and
adapter each passed 88 debug, 43 release, one conditional and eight
additional checks. The dependent passed 46 and ignored one timing
test. The standalone build with no Exact3 tree configured produced
the same joined K source. All fourteen rows remain at rung 3 pending
independent review.
