# Camera values and refusals

Run `./check.sh` with the pin, Rust tree, compiler and scratch variables
in [PORTING](../../../PORTING.md). The local command builds this group,
checks the committed Rust vectors and seeded faults, builds the full
production join, runs the original render-core and exact-game-2d suites
in an isolated overlay and writes evidence.json in the scratch directory
printed on success. It checks every renderer ledger against Rust and
adapts line counts to the shared inventory in scratch only. Both
`CARGO_TARGET_DIR` and `LASER_CACHE_DIR` should be outside the checkout.
Use a pinned Rust workspace in `RUST_TREE`. The parent runner uses
`RC_JOIN_CHECK=1` in a disposable copy to share its integration build.

* `./check.sh smoke` checks the Rust oracle, Lean on both targets, three
  native test arms and Wasm execution under Node.
* `./check.sh build` builds the native static library and Wasm module
  without the Rust source tree or a Rust environment variable.
* `./check.sh record` writes freshly harvested vectors in scratch. Inspect
  them before copying them into oracle/vectors.txt.
* `./check.sh bench` rotates shipping Rust, K, a flat Rust control and a
  second shipping sample for 200,000 projections. Four warmups precede
  21 measured rounds. Compare the median paired percentage change using
  the same inputs and require a matching checksum every time. See
  [raw samples](oracle/review-paired.csv) and [limitations](research.md).

## Call boundaries

* `rc_camera_at` mixes endpoints. `rc_view_build` consumes 39 words.
  Each camera has ten pose words followed by lens tag, size, near and
  shifts. Phase, surface extent, pixel mode, virtual extent, integer
  scaling, snapping and a development fault follow the two cameras.
  K writes 26 words for the column-major matrix, viewport, virtual size,
  translation and snapping. Discard the buffer on failure.
* `rc_view_project` borrows the 26 words and a nine-word query. Its last
  word requests plain, paired, surface or virtual output. Only a pair
  writes the last three output words. NaN results compare by class and
  every other projection value compares bitwise.
* `rc_fault_selected` takes the shared one-based fault record. Zero means
  absent. Mask words and Rust discriminants start at bit zero.
* `rc_list` publishes the immutable list declaration. The Rust adapter
  holds static references and supplies the zero-sized Listed witness.
* `rc_refusal_span` validates the argument sequence and publishes the
  decimal code and range. `rc_refusal` writes the five code bytes and,
  in development, the message with references to variable-length
  arguments. K owns number formatting, hexadecimal slots, vertex tags,
  punctuation and layout names. The host lends typed string and format
  arguments, collects the pieces and raises the panic.
* `rc_receipt_part` emits the inline bytes and requests any borrowed
  final chunk. Rust visits the external data enum, drives the fallible
  callback and propagates the first error. No second payload copy or
  fixed message size limits a caller's text. The 512-byte scratch holds
  the catalog's literal and numeric portions plus argument references.

## Interface and ownership

The shared types in ../types.lsrk describe indices in the renderer. The
flat ABI lends the corresponding rows for one call. A rejection publishes
no view, projection or list. A trap invalidates all unpublished output.
No operation retains a caller pointer or charges a session allocator.

| Rust item | K interface | Owner |
|---|---|---|
| ORTHOGRAPHIC_DEPTH | RC_ORTHOGRAPHIC_DEPTH | View constant in world units |
| ViewMath, ViewMath::of | RcViewMath, rc_view_math_of, rc_view_build | Rust of calls K through new and rc_view_build. rc_view_math_of is the K-only helper exercised by the replay |
| ViewMath::phase, size | phase, width, height | Rust reads the stored phase and extent |
| ViewMath::matrix, viewport | words 0..16 and 16..20 | Rust borrows the matrix and selects a pixel viewport or the full extent |
| ViewMath::virtual_size, camera_translation, snapping | words 20..22, 22..25 and 25 | Rust selects pixel values or the surface size, zero translation and no snapping |
| ViewMath::project | rc_view_project | K returns visibility and surface coordinates |
| ViewMath::project_2d_pair, project_2d | rc_view_project | K computes both triples and selects the requested space |
| camera_at, new, new_pixel, screen, mirrored | rc_camera_at, rc_view_build, rc_screen_matrix, rc_mirrored | Rust screen calls the K schedule matrix. K handles interpolation and mirroring |
| Place(pub Pose), Clone, PartialEq | RcPlace.pose, rc_place_equal | Pose owner supplies ten words, cloning copies the value |
| Place::ID, LIST, INDEX, CLASS | rc_place_id, rc_place_list, rc_place_index, rc_place_class | The K declaration uses checked macro literals for both IDs and the index |
| list(), Place::LISTED, Look | rc_list | K describes the list and sole look. Host supplies its Rust trait witness and static references |
| RenderFault and all variants | RcRenderFault.tag, rc_fault_selected, rc_fault_bit, rc_fault_active | Renderer holds two mask words. K checks the development switch and declaration-order tags. See the variant table in ../README.md |
| refusal, Argument, Refusal | RcArgument, RcRefusal, rc_refusal_span, rc_refusal, rc_receipt_part | K selects a declaration, argument order, text and wire chunks. Caller owns input strings and the fallible sink |
| refusal::raise_refusal, refusal::raised | game/data delivery boundary | Reexports. Host raises the panic and owns the immediate-abort slot |
| VertexFormats, role_name, sampled_name | rc_layout, rc_refusal_name | K supplies names. Adapter transports enum discriminants |
| Debug for public value types | Rust type facade | Host diagnostics |

The Rust tests and providers stay in place. The overlay changes only
scratch sources. `oracle/prepare.py` takes Rust signatures in declaration
order and emits calls into the committed K catalog. The component's
associated constants bind the literal IDs from K. The original macro
in the store crate computes those IDs. Both IDs and the index are
checked against the unmodified Rust crate on every differential run. Rust keeps the public types, trait and
callback ABI, static references, panic transport and delivery sidecar.

## Audit controls

The runner compares all 11 values entries and the schedule screen matrix, forces
each binding to return before calling K, then substitutes an incorrect
result after a successful call. Both changes must be detected separately.
The serial Rust suite records actual joined entry names for every assigned
test. Other renderer groups supply some of those operations. The dedicated
probe exercises the values entries independently. Its 90 rejected view
requests compare the panic contents in development and delivery profiles.

Four additional views compare all seven accessors under both profiles.
The test-configured Rust reference sends projection fault selectors 1,
2 and 3 alongside their unmodified controls. The diagnostic replay covers
maximum integer widths and negative subnormal formatting. It compares
every output at its exact length and verifies refusal one byte below it.

The input is typed renderer data. There is no parser, deserializer or
serde derive in this group. Encoders lend the entire payload to the sink.
Length travels to K as u64. The low four wire bytes are part of the
Rust receipt format, including when the payload exceeds u32::MAX.

## Scaffolding

The group has 589 Rust lines for the oracle, probe, shared marshalling
and timing, 357 Rust adapter lines and 392 K replay lines. Python adds
49 lines for overlay generation and 601 for checks, harvesting and probes.
The parent group runner contributes another 198 lines. Generated bindings,
the scratch wrappers and the two vendored base files are excluded from
the port totals.

## Repeating the mutation sweep

Run `./check.sh smoke` first. Each trial uses the K in the mutation
copy and verified Rust answers in oracle/vectors.txt. The fast command
runs just the affected tables and guards. The full command runs the
whole group replay on Wasm if the fast command accepts a fault.
The default check verifies file and test hashes, provider and runner
hashes, compiler identity and outcomes in [sweeps.json](oracle/sweeps.json).
Only rerun affected files. The example below runs the seven files on
a change to the shared vectors.

```sh
cd ..
export TMPDIR="$CARGO_TARGET_DIR" PYTHONDONTWRITEBYTECODE=1
results=$(mktemp -d "$TMPDIR/values-sweep.XXXXXXXX")
for unit in faults catalog looks refusal view project mirrored
do
    kmutate "values/$unit.lsrk" --root . --max 40 --jobs 2 --seed 1 \
        --out "$results/$unit.tsv" \
        --fast "python3 -B values/oracle/sweep.py fast $unit" \
        --run "python3 -B values/oracle/sweep.py full"
done
```

Review survivors and document each equivalence in
`values/mutation-survivors.tsv`. To publish the reviewed sample from
the parent directory, run `python3 -B values/oracle/record_sweeps.py "$results"`.
The two unchanged base files are verified against the latest snapshot.
