# exact-logic-abi in Laser K

The ABI has two distinct entry points for opcode 5. Dispatch treats it as an overlay. Draw treats it as a canvas request. All text enters as UTF-8 bytes. Scalars have fixed widths and floating values travel as raw bits.

## Interface and ownership

The table maps the pinned public interface. See coverage.csv for what has passed.

| Rust item | K counterpart | State and publication |
|---|---|---|
| ABI, MAX_MESSAGE | LABI_VERSION, LABI_MAX | K constants, mirrored in the Rust type interface |
| metadata_request, activate_request | labi_simple, labi_header | K writes version and operation |
| bind_request | labi_simple | K length-prefixes an opaque plan |
| call_request | labi_send_call, labi_outcome, labi_snapshot | Borrow the store snapshot and socket turn. K selects the operation and orders fields |
| overlay_request | labi_send_overlay | K orders the answer, write arguments and optional replies |
| metadata_reply, unit_reply | labi_decode, labi_result | K checks kind, fields and end before publication |
| call_reply | labi_effects, labi_result, labi_decode | K validates the full effect batch and orders host Store requests. A Store failure stops subsequent requests |
| overlay_reply | labi_decode, labi_overlay_reply | K separates absent, present, unavailable, unknown and malformed replies |
| Session, Session::new, Session::output, Session::dispatch | LabiRecorders, labi_copy, labi_call, labi_encode, labi_publish | One session per data source. K selects the callback and constructs its reply. Replace the last output on success only |
| draw module, draw::draw_request, draw::read_draw_reply | labi_send_draw, labi_lists | Borrow arguments and frame, return owned wire bytes or decoded lists |
| draw::Recorders, Default | LabiRecorders | One context handle per live canvas. K selects, reuses, resets or removes a slot |
| Session::draw | labi_draw, labi_select, labi_send_lists, labi_publish | Draw callbacks use the selected context. Retirement has no callback |
| export!, exact_logic_stateless, exact_logic_abi | labi_export | K selects version and state declaration |
| exact_logic_create, exact_logic_destroy | Session lifetime and labi_export | Foreign pointer box owns the callback instance and its K state |
| exact_logic_alloc, exact_logic_dealloc | labi_export | K admits the byte loan. The exporting module owns paired pointer allocation and release |
| exact_logic_call, exact_logic_output, exact_logic_output_len | labi_export, labi_copy, labi_publish | Check call pointers and byte limit before borrowing. The last output loan ends at replacement or destruction |
| export_draw!, exact_logic_draw | labi_export, LabiRecorders, labi_draw | Session-thread context handles, same output loan as dispatch |

The adapter translates between Rust types and K scalar fields and byte spans. It must invoke the external DataSource, Store, Plan and Context2d APIs and present Rust-owned return types. No pointer is retained by a codec call. An unexpected trap discards the candidate. There is no suspended job or credit protocol.

## Calling convention

The inputs to the codec are a byte loan and a sequence of u64 fields. Scalar fields are values. A span packs a u32 offset in the low word and a u32 length in the high word. All ones means absent. The adapter flattens foreign types in `oracle/adapter/fields.rs` and projects results in `projection.rs`. Plan and Value conversions at that boundary use exact-plan. K checks value boundaries, tags, depth, text, counts and finite numbers before returning spans for decoding.

* `labi_simple` accepts opcodes 0 through 2, reports the required length on a short loan and returns zero on refusal.
* `labi_encode` returns the byte count in the low word and the error in the high word. Measure with an empty loan, then fill an exact-size unpublished buffer. Modes 0 through 6 are call, draw, metadata response, acknowledgement, effects, overlay reply and draw reply. Modes 7 through 13 are result, outcome, overlay request, retirement, header, bytes and pairs.
* `labi_decode` modes 0 through 9 are dispatch, draw, metadata, unit, effects, overlay, lists, result, outcome and version. The first three output slots hold bytes consumed and two diagnostic operands. The low word counts slots including those three. Error 99 asks for more slots and a retry. Bit 31 of the count requests a grants observation on a refused call. Error 82 requests Plan validation before reporting trailing bytes on bind. Other nonzero errors terminate decoding.
* The first dispatch field selects metadata, bind, activate, answer, parse, overlay, targeted answer or targeted parse. The adapter invokes the selected operation, then loans its result to K. Store effects are performed in descriptor order. Host errors return immediately.
* `LabiRecorders` owns the arena for published output and a dense slot table. A failed stage pops its suffix. A successful stage replaces the prior bytes. Generated owner bindings support copies, so the Rust slice API caches one immutable copy until the next publication. The low two bits of a successful slot action select reuse, create, reset or swap-remove. The external context bank follows that order. Exported drawing banks are thread-local and keyed by session address for the thread's lifetime.

## Checks

Run `./check.sh` here with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR` and `RUST_TREE` set. Use the reference's pinned Rust toolchain. In the coordinated environment `KPORT` supplies the two pin files. In independent checkouts the driver queries Git for each commit using the executable and reference paths. With a detached binary or unpacked reference, supply `COMPILER_PIN` and `EXACT3_PIN` from their build provenance. The driver also records the binary digest and the output of `rustc --version`.

This needs offline Cargo dependencies, the normal native toolchain, Python 3 and Node. Generated files stay in `$CARGO_TARGET_DIR/logic-abi`. The driver recreates the scratch subdirectory `tree`, checks each generated vector file against the committed copy and writes `evidence.json` in scratch. Replacing committed evidence is a separate, explicit review step. Paths in evidence use `$SRC` for this crate and `$WORK` for the scratch directory. Commands run in `$WORK` unless they name a different working directory.

* `./check.sh k` builds both native libraries and replays the committed vectors with `RUST_TREE` unset.
* `./check.sh collect` harvests fresh differential fixtures for inspection. It leaves them in scratch.
* `./check.sh bench` writes paired release measurements to `bench.csv` in scratch.
* The modes share scratch space. Run them sequentially.

To build both libraries with no Rust source tree, run the following in a configured environment.

```bash
work="$CARGO_TARGET_DIR/logic-abi"
mkdir -p "$work"
while read -r part; do cat "$part.lsrk"; echo; done < order > "$work/logic.lsrk"
cat types.lsrk session.lsrk owner.lsrk > "$work/state.lsrk"
cd "$work"
"$LASER" build logic.lsrk --lean --release --emit-abi bindings --static-lib liblogic.a
"$LASER" build state.lsrk --owner LabiRecorders --lean --release --emit-abi owner --static-lib libstate.a
"$LASER" build logic.lsrk --target=wasm32 --lean --release --wasm-export laser_labi_encode --wasm-export laser_labi_decode -o logic.wasm
```

Wasm supports the portable codec here. The persistent owner and the exported callback bridge run natively.

## Additional fault checks

For each top-level implementation file, run the following from the crate directory with `TMPDIR` set to writable scratch. The copied crate is the working directory for the command. The default sample is up to 40 faults per file with seed 1.

```bash
for file in *.lsrk; do
    command='python3 oracle/mutate.py'
    case "$file" in
        header.lsrk) command="$command header" ;;
        owner.lsrk|session.lsrk) command="$command owner" ;;
    esac
    kmutate "$file" --root . --run "$command" --jobs 2 --out "$TMPDIR/$file.tsv"
done
```

The driver joins K from the current copy, runs its committed vectors, and can call the generated native bindings for boundary tests that exceed the portable replay buffers. `python3 oracle/rescan.py` applies the recorded non-equivalent survivors again in scratch, after first proving the unmodified copy passes. The TSV `mutation-survivors.tsv` explains equivalent changes. A compilation failure is insufficient for the targeted rerun.

## Size and scope

The local K modules total 1,405 lines. The vendor snapshot adds 2,191 lines. These are byte-for-byte copies from the Plan and data-seam directories at e1c90be6094dc85ccd981abd5e15452454bd286b, including the Plan copy of base text snapshot 002 and the seam copies of grants functions. The order file lists the joined subset. Scaffolding and vendor files are excluded from coverage.

Scaffolding comprises 1,145 Rust adapter lines, 1,486 Rust oracle and probe lines, 456 Python lines, 412 K replay lines, 34 JavaScript lines and 7 shell lines. These are physical line counts before generated bindings, vectors and generated test functions.
