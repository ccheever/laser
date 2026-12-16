# Player audit response

## 6. Missing freestanding Wasm symbol

Clang 18 lowered aggregate copies to `memmove` on the reviewer's Linux host. The player, joined Audio and replay builds now pass `--wasm-shim oracle/wasm.c` on every host. This defines the overlapping copy in the module, with volatile accesses to prevent recursive lowering. It has no player logic. Use the flags in `oracle/check.py` when invoking the compiler directly.

On macOS arm64, `./check.sh build` without the Rust source environment built both production modules. The full check also built and executed the Wasm replay. After both commands with the same target directory, run this extra test.

```sh
S="$CARGO_TARGET_DIR/exact3/player"
node oracle/memmove.mjs "$S/port.wasm" "$S/joined_audio.wasm" "$S/suite.wasm"
```

Each module had zero imports and passed 18,785 cases comparing overlapping moves in either direction, self-copies, zero lengths and return addresses with the JavaScript reference. Linux x86-64 was unavailable here.

## 7. Channel order and ring progression

`audit_stereo_channels` checks every left and right sample bit including negative zero and a trailing canary. `audit_pop_cursor` drains a three-slot ring and checks its head, count, status, wrap and empty pop. The full check reverses both assignments and increments the head by two in separate builds. Both faults fail. The three equivalent changes among 120 sampled changes are explained in `mutation-survivors.tsv`.

## 8. Missing or ignored stretch result

`oracle/adapter/calls.json` identifies the K entries required by each original case. Only calls that returned through the generated binding count. The original suite does not directly exercise the public stretch wrapper. A separate Rust control calls that API with the regenerated Rust fixture inputs. Its ordinary run must see `ply_stretch` and return every expected value. A second run changes only that K return by one and must fail the same assertion. Skipping the call fails the positive trace. Returning the Rust answer despite the call fails the negative control. Separate scratch runs confirmed exit 1 for both adapter faults. The control is excluded from the 32 original cases and the 17 dependent cases.

## Generated inputs and remaining ownership

The full check runs `oracle/generated.rs`. Each of the four comparisons runs one million inputs. Batch decoding checks canonical bytes and structured failures. Realtime admission checks status, queue length and drops. Both sound bank readers compare canonical bytes or the public refusal text. The corpus includes every tag byte, malformed UTF-8, truncated records and lengths around the 64 KiB packet limit. Counts are in `evidence.json`.

The text and nested Audio number tables now match base 006. The older directory name inside Audio follows the vendored path. Every full and standalone build checks the actual bytes. The source rows remain partial for Rust synchronization, scheduler calls, typed state, output error formatting and size conversions. See `coverage.csv` for the split.

## Final review on compiler update 4

### F2 and P6. Volume publication

The original `master_volume_survives_silent_interruptions_and_route_changes` test must pass normally and fail when the stopped bit returned by `ply_volume` is inverted. The perturbation only runs for a stopped store. The separate level validation cannot trigger it. A patch substituting the original Rust bit expression for the stored K result therefore fails the negative control. `audit_stopped_volume` checks 0 and 1000 with the stop flag, 1000 without it and 1001 on both paths. The vector stage also changes the flag to 16384.

### F5. Superseded edits

Removed the preliminary pack, generation, chunk, render, reserve, rate, start, copy and stereo replacements that disappeared during later whole-body replacements. The adapter now checks each remaining text replacement for exactly one match. The callback, configuration, storage and ledger requests still come from K. The original stream and realtime tests require their entry traces.

### F6. Wasm artifact size

The link now feeds Node's WebAssembly module reader. The check requires zero imports and records sorted player export names in place of the toolchain-dependent byte count. The full check executes the Wasm suite. The separate overlap checks still cover all three emitted modules.

### F7. Unobserved exports

The added Rust ABI tests compare the private paths for stream packing, generation wrap, music gains, packet reads, bridge requests, ring advancement, clock skipping and reservations. The harness compares local exports against the union of original and supplemental traces. It reports each population separately. A supplemental call never earns an original test credit.

K now constructs the master volume, tick rate, bank, unsupported rate and player opening messages. Exact-size and one-byte-short tests cover all five forms. Audio supplies the nested reason. The public API still uses Rust storage, scheduling and synchronization as detailed in the coverage file.

## Independent audit, round 2

The reviewer confirmed the existing rows. P-N7 is equivalent through the current callback, which tests the rate before trying the lock. The direct ABI cases now exercise zero frames, rate mismatch, no active stream, busy and ready together. The exact branch reorder failed comparison 189 in a scratch copy. The stretch result control from round 1 finding 8 remains a separate Rust assertion.

### Realtime output

The realtime destinations now use u64 frame counts and offsets. Rust lends a block for each channel write and bounded windows for clearing the tail. K computes the prefix to preserve in each window, including an odd trailing sample and failure paths. The large-offset checks exercise arithmetic for more than two full u32 windows without allocating a multi-gigabyte buffer. This change does not widen the non-realtime Player sample store.

The first output sweep exposed four missing cases. The new checks distinguish failed and successful bank opens, increment a nonsaturated drop counter, keep a packet pending at the command limit and distinguish an exact fit from one byte too little. The new sweep refused 38 of 40 changes. Both remaining changes give equal outputs at equality.

### Return paths

The harness checks the generated consumers against the reviewed sources in `oracle/adapter/consumers.json`. The source checks rejected both restoring the stock body and retaining the K call before returning the stock body in 43 changed methods with matching Rust names and occurrence counts. These variants stop before Rust typechecking. Extra helpers and methods with changed multiplicity have no individual stock substitution. The complete generated modules are still checked.

In a fresh test process for each of 71 local bindings reached by the original and supplemental test binaries, the wrapper calls K, traces success and replaces the returned value with an error. Each run must fail the selected test with that error. The separate value controls alter successful results and check specific Rust assertions. The evidence lists these three checks separately.
