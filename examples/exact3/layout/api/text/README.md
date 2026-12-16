# Layout text

This group owns the shaping boundary and immutable lines in exact-layout.
The shared declarations in ../shared.lsrk and the layout unit and core
sources precede SOURCES. Use ./check.sh with LASER, LASER_LEAN_CHECK,
RUST_TREE, K_PIN, CARGO_TARGET_DIR, EXACT3_PIN and LASER_CACHE_DIR. Select
the pinned Rust toolchain with RUSTUP_TOOLCHAIN. Use ./check.sh bench
for paired optimized samples of paragraph hashing over mixed UTF-8.
Alternate order and check each answer. Report elapsed ns and backing bytes.

## Ownership contract

* The session lends capacity. Paragraph clients hold references to immutable
  text by allocation identity. K validates UTF-8, allocates a fresh identity
  on detachment, maintains the rolling hash and publishes a new span on success.
  Readers borrow spans for one call. Glyph advances and offsets travel as bits.
* The shaper takes a borrowed request. K owns validation, fallback and the
  deterministic result, including cluster order and both safety maps. Jobs
  hold submitted inputs and tickets. External providers answer requests.
* Producers own lines until a successful insertion. A lookup owns its
  offer and remembers its first arena even at zero credit. A poll charges
  one unit before up to 256 parts. Equality gives a new hold on the existing
  ID and returns the unused offer for retirement. Cancellation returns it
  to the original arena. IDs increase even when storage is recycled.
  Readers can outlive the last ID reference. Graph drains returned lines.
* The cache slot owns a typed handle until close. Its client supplies
  construction, payload operations and close through explicit actions.
  The adapter downcasts the current projection and passes its availability
  to K. It holds the Rust borrow through the caller’s callback. The graph retains its own Steps queue. A trap discards unpublished state and exact charge.

The native overlay builds a second archive with `--owner LaTextStorage`.
K retains the paragraph bytes and rolling hash, the line blocks and
both radix indexes across calls. It grows arenas and assigns slots for
the typed Rust views. The Rust API requires Rc and Weak identities,
borrowed strings and Rc<Vec<LineRecord>> values. A paragraph supplies a stable
String view at construction, reusing an owned input allocation.
Only the suffix returned by K is appended to this view. [NOTES.md](NOTES.md) describes
the owner build and the portable slice-based interface.

### Shared services in the runtime build

The gate uses the lead's modules and consumer helpers to construct
exchange.lsrk and imports postings.lsrk beside it. Both files have
digests in evidence.json. Private entry services come directly from
the lead's shared directory. The lead join and the public SOURCES
manifest keep their original order.

| Rust operation | K service used by the adapter |
|---|---|
| LineTable poll, retain, records and release | la_line_hold_poll, la_line_hold_share, la_line_hold_current, la_line_hold_release and la_line_view_begin/end |
| LineGlyph::hash | la_glyph_hash_with and a named writer that captures six typed calls |
| InlineCacheSlot operations | la_inline_new, la_inline_with and la_inline_close over the retained K descriptor |
| DeterministicShaper::shape | la_text_shape_window, la_shape_issue, la_shape_collect, la_shape_batch_with and la_shape_poll_with |
| Run transfer | la_post_receive, la_post_finish and la_shape_dispose on LaPostedShape rows |

Each synchronous window borrows one paragraph and separate glyph
and flag buffers. The K collector acknowledges the row ID. K checks
the reply and retires the post before Rust reads the returned words.
The direct K operation remains available when the stock shape method
permits an input the posting checker would reject. The lead's separate
dispatch test covers pending, malformed replies, sharing and disposal.
See NOTES.md for the open provider and Rust lifetime limits.

## Public interface

The index below follows the lead's names. Rust spelling for a field in a
record denotes the corresponding shared field. Numeric IDs are values.
### src/shaper.rs · text

| Rust item and public members | K interface |
|---|---|
| `BidiLevel { 0 }` | `u8` |
| `FeatureSetId { 0 }` | `u32` |
| `Lang { 0 }` | `u32` |
| `Script { 0 }` | `u32` |
| `FontInstance { 0 }` | `LaFontInstance` |
| `FontId` | `LaFontInstance` |
| `FontId` | `la_font_id` |
| `FontInstance<Default>::default` | `la_font_instance_default` |
| `FontInstance::CUSTOM_STACK_BASE` | `LA_FONT_INSTANCE_CUSTOM_STACK_BASE` |
| `FontInstance::GENERIC_BASE` | `LA_FONT_INSTANCE_GENERIC_BASE` |
| `FontInstance::generic` | `la_font_instance_generic` |
| `FontInstance::custom_stack` | `la_font_instance_custom_stack` |
| `FontInstance::generic_spec` | `la_font_instance_generic_spec` |
| `FontInstance::custom_stack_spec` | `la_font_instance_custom_stack_spec` |
| `FontInstance::at_size` | `la_font_instance_at_size` |
| `FontInstance::size` | `la_font_instance_size` |
| `Glyph { id, advance, x_offset, y_offset, cluster }` | `LaGlyph` |
| `FontMetrics { ascent, descent, line_gap, x_height, alphabetic_baseline, ideographic_baseline, hanging_baseline }` | `LaFontMetrics` |
| `ShapeParagraph` | `LaShapeParagraph` |
| `ShapeParagraph::with_capacity` | `la_shape_paragraph_with_capacity` |
| `ShapeParagraph::push` | `la_shape_paragraph_push` |
| `ShapeParagraph::ptr_eq` | `la_shape_paragraph_ptr_eq` |
| `ShapeParagraph::hash` | `la_shape_paragraph_hash` |
| `ShapeParagraph::as_str` | `la_shape_paragraph_as_str` |
| `ShapeParagraph<Default>::default` | `la_shape_paragraph_default` |
| `ShapeParagraph<From ref_str>::from` | `la_shape_paragraph_from_ref_str` |
| `ShapeParagraph<From String>::from` | `la_shape_paragraph_from_string` |
| `ShapeParagraph<Debug>::fmt` | `la_shape_paragraph_debug_fmt` |
| `ShapeParagraph<AsRef>::as_ref` | `la_shape_paragraph_as_ref` |
| `ShapeParagraph<Deref>::Target` | `LaSpan into validated UTF-8` |
| `ShapeParagraph<Deref>::deref` | `la_shape_paragraph_deref` |
| `ShapeParagraph<PartialEq>::eq` | `la_shape_paragraph_partial_eq` |
| `ShapeParagraph<PartialEq ref_str>::eq` | `la_shape_paragraph_partial_eq_ref_str_eq` |
| `ShapeParagraph<Hash>::hash` | `la_shape_paragraph_write_hash` |
| `ShapeRequest { paragraph, shared, target, context, font, features, level, script, lang }` | `LaShapeRequest` |
| `BitSet` | `LaSpan of bits` |
| `ShapedRun { glyphs, font, unsafe_to_break, unsafe_to_concat }` | `LaShapedRun` |
| `ShaperCapabilities { range_in_context, unsafe_to_break, unsafe_to_concat }` | `LaShaperCapabilities` |
| `Segmentation { boundaries, provider, version }` | `LaSegmentation` |
| `ShapeTicket { session, generation, job_id, node, epoch, run_index }` | `LaShapeTicket` |
| `ShapeInput { paragraph, target, context, font, features, level, script, lang, metric_revision }` | `LaShapeInput` |
| `ShapeInput<Ord>::cmp` | `la_shape_input_ord_cmp` |
| `ShapeInput<PartialOrd>::partial_cmp` | `la_shape_input_partial_ord_partial_cmp` |
| `ShapeInput::request` | `la_shape_input_request` |
| `ShapeRequest::is_valid` | `la_shape_request_is_valid` |
| `ShapeRequest::accepts` | `la_shape_request_accepts` |
| `ShapeRequest::accepts_glyph` | `la_shape_request_accepts_glyph` |
| `ShapeBatch { requests }` | `LaShapeBatch` |
| `CollectShapes` | `LaCollectShapes dispatch` |
| `CollectShapes::reserve` | `la_collect_shapes_reserve` |
| `CollectShapes::collect` | `la_collect_shapes_collect` |
| `CollectShapes::poll_batch` | `la_collect_shapes_poll_batch` |
| `FALLBACK_BYTES_PER_POLL` | `LA_FALLBACK_BYTES_PER_POLL` |
| `Shaper` | `LaShaper dispatch` |
| `Shaper::collector` | `la_shaper_collector` |
| `Shaper::shape` | `la_shaper_shape` |
| `Shaper::poll_shape` | `la_shaper_poll_shape` |
| `Shaper::poll_text` | `la_shaper_poll_text` |
| `Shaper::metrics` | `la_shaper_metrics` |
| `Shaper::fallback` | `la_shaper_fallback` |
| `Shaper::fallback_window_limit` | `la_shaper_fallback_window_limit` |
| `Shaper::fallback_is_edit_local` | `la_shaper_fallback_is_edit_local` |
| `Shaper::fallback_window` | `la_shaper_fallback_window` |
| `Shaper::word_boundaries` | `la_shaper_word_boundaries` |
| `Shaper::capabilities` | `la_shaper_capabilities` |
| `DeterministicShaper { em }` | `LaDeterministicShaper` |
| `DeterministicShaper<Default>::default` | `la_deterministic_shaper_default` |
| `DeterministicShaper<Shaper>::fallback_is_edit_local` | `la_deterministic_shaper_shaper_fallback_is_edit_local` |
| `DeterministicShaper<Shaper>::shape` | `la_deterministic_shaper_shaper_shape` |
| `DeterministicShaper<Shaper>::metrics` | `la_deterministic_shaper_shaper_metrics` |
| `DeterministicShaper<Shaper>::fallback` | `la_deterministic_shaper_shaper_fallback` |
| `DeterministicShaper<Shaper>::word_boundaries` | `la_deterministic_shaper_shaper_word_boundaries` |
| `DeterministicShaper<Shaper>::capabilities` | `la_deterministic_shaper_shaper_capabilities` |

### src/lines.rs · text

| Rust item and public members | K interface |
|---|---|
| `LineRecord { bytes, source, origin, height, baseline, used, forced, glyphs, text_ranges, selection_extension, inline_extent, atomics }` | `LaLineRecord` |
| `PartialEq` for LineRecord, LineSelectionExtension, LineTextRange and LineAtomic | `la_text_equal` on canonical words |
| `LineRecord::bounds` | `la_line_record_bounds` |
| `LineSelectionExtension { source, advance }` | `LaLineSelectionExtension` |
| `LineTextRange { character, source, position, width }` | `LaLineTextRange` |
| `LineGlyph { glyph, face, source, position }` | `LaLineGlyph` |
| `LineGlyph<PartialEq>::eq` | `la_line_glyph_partial_eq` |
| `LineGlyph<Hash>::hash` | `la_line_glyph_hash` |
| `LineAtomic { node, source, bounds }` | `LaLineAtomic` |
| `LinesHash` | `LaLinesHash` |
| `LinesHash::of` | `la_lines_hash_of` |
| `LinesHash::add_glyphs` | `la_lines_hash_add_glyphs` |
| `LinesHash::add_part` | `la_lines_hash_add_part` |
| `LinesHash::lines` | `la_lines_hash_lines` |
| `LinesHash::is_empty` | `la_lines_hash_is_empty` |
| `LinesHash::finish` | `la_lines_hash_finish` |
| `LineIntern` | `LaLineIntern` |
| `LineIntern::new` | `la_line_intern_new` |
| `LineIntern::of` | `la_line_intern_of` |
| `LineIntern::into_records` | `la_line_intern_into_records` |
| `LineIntern<Drop>::drop` | `la_line_intern_drop` |
| `LinesId<PageKey>::slot` | `la_lines_id_page_key_slot` |
| `InlineCacheTable` | `LaInlineCacheTable dispatch` |
| `InlineCacheTable::as_any_mut` | `la_inline_cache_table_as_any_mut` |
| `InlineCacheTable::close` | `la_inline_cache_table_close` |
| `InlineCacheSlot` | `LaInlineCacheSlot` |
| `InlineCacheSlot::with_if_present` | `la_inline_cache_slot_with_if_present` |
| `InlineCacheSlot::with_or_init` | `la_inline_cache_slot_with_or_init` |

## Checks and boundaries

Run `./check.sh build` without a Rust tree for Lean verification and
release libraries on native64 and wasm32. The default `./check.sh` also
rebuilds the reference vectors, rejects changes against the checked-in
answers, runs Pilot, optimized native, sanitizer and Node Wasm checks,
tests the joined graph and runs the original Rust suites in a scratch
workspace. See [evidence.json](evidence.json) and [research.md](research.md).
The [consumer notes](NOTES.md) explain the slot and storage protocols.

The gate writes its report to `$CARGO_TARGET_DIR/text/evidence.json`.
It leaves the checked-in snapshot intact. When the lead deletes the
snapshot in a temporary group, the gate supplies a fresh report there
too. The compiler commit comes from K_PIN. Cargo JSON supplies library paths.
Only the libraries for standalone rustc have release LTO disabled.
For the ignored paid-by-use test on macOS, the gate exposes llvm-nm as
nm on a scratch PATH so the Rust test can use GNU-style options.

Sweep only a changed implementation. For the new retained-owner,
span and page fixtures, set `file` to `owner`, `span` or `paged`.
From the group directory, an example for changed page logic is

```bash
cd ..
file=paged
kmutate "text/oracle/$file.lsrk" --root . --jobs 2 --max 40 \
  --fast "cd text && python3 -B oracle/fast.py $file" \
  --run "cd text && python3 -B oracle/fast.py $file --all" \
  --out "$CARGO_TARGET_DIR/text/$file.tsv"
```

The fast stage runs the selected fixtures on Wasm. Survivors get
the same tests on all three Laser arms. For the other implementations,
`python3 -B oracle/fault.py` from text replays the committed public
vectors and private fixtures on Wasm. Use `--delivery` for postings.
[The search records](oracle/sweeps.json) distinguish the original
input hashes from follow-up tests. The main gate verifies the reports
and records drift separately from the answer tests.

The normal gate replays the changed call paths in
[oracle/witnesses.tsv](oracle/witnesses.tsv). Each original path must
meet its expectation. The negative tests require a contract violation. The loosened
version must succeed on the same input. The other tests require the original to succeed and the
mutation to fail. Equivalent mutations
are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The unchanged UTF-8 snapshot and the lead's sources are dependencies.
The search covers the six local implementations listed in SOURCES,
six ABI bridges and the retained owner. Both Wasm fault builds run
all stock vectors. The delivery build uses the default Wasm stack for
cross-module arena loans. The separate large line fixtures use 1 MiB.

K accepts UTF-8 through paragraph construction. Requests borrow validated
bytes. Line glyph storage and equality preserve raw u32 float payloads.
Source indices in the native API retain all 64 bits. K uses paired
words for packed line ranges, and u64 for request bounds. Physical
loans, record counts, shared LaSpan and LaRange still use u32. K selects UTF-8 windows for Debug and shaping.
RTL windows start at the high end. K commits the last accepted cluster in a
two-word cursor. Adjacent glyph windows have no overlap.
Paragraph comparison takes two independent streams of bounded loans.
For long native strings the adapter gives K the 64-bit length and
endpoint bytes. K validates and selects pages, then rebases clusters.
The view uses 1 MiB spans. The backing sessions transfer the rolling
hash at a scalar boundary. The 64-bit refusal test borrows a real
4,294,967,303-byte zero-filled string. It needs that virtual address
space. The largest retained paragraph in the check is 430,000,000 bytes.
Deterministic fallback needs the byte count and raw font bits.
Rust's usize part budget can exceed u32. The K entry `la_text_credit` limits work to one
packed record and returns all unused credit as u64.
A byte range is relative to the paragraph, while line storage uses offsets
in u32 words. Exact3's native hash has 64-bit length and discriminant
fields. K uses that same stream on both targets. A hash hit is only a
candidate. The table compares all fields before retaining an ID.

The Rust overlay is for tests only. It passes Rust values to generated
bindings and reconstructs Rust views for callers. It keeps graph-owned
release callbacks, Rust-specific Rc and Weak identities, trait objects,
formatter output, external providers and the existing scene encoder.
It converts the const font constructors to runtime functions in scratch.
K supplies the public font constants and constructors. This experiment
does not support using the overlay in a Rust const expression.
No other group's Rust bodies are substituted.

### Independent checks

The full gate regenerates the Debug visibility transitions and compares
the entire table. It checks vendored text against the newest published
base snapshot. A detached API copy can set BASE_SNAPSHOTS to the same
snapshot directory. The generator compares Rust with the native K
exports on every scalar, surrogates, and seeded mixtures of valid and
malformed UTF-8. Both paragraph constructors see each generated string.
Copied float fields compare by bits. Only constant-foldable arithmetic
NaNs in the focused metrics check compare by class. The runtime
comparison checks all seven fields bit for bit, including NaNs, with a
fresh K trace per call on one million random inputs and 0x7fc12345.
The focused cases use both zeros,
both infinities, positive and negative subnormals, quiet and signaling
NaNs and a finite control. They vary each glyph component independently.
The native Rust oracle copies NaN payloads on assignment and quiets
signaling NaNs during metric multiplication. The K ABI preserves the
input bits before conversion to K f32, which can canonicalize NaNs.

The wide fixture uses the same program in the reference and the
overlay. The dispatch probe records four scenarios for each operation
and which generated K bindings returned successfully during that
operation. Fixed defaults have no input to vary. Stateful cases vary
the paragraph, direction, previous cluster, metric, record or budget.
The probe compares the answers before substituting each Rust-only
execution in turn and requiring rejection. It also reruns each entry
with one K result changed after the generated binding checked its
status. Unchanged observations fail. Only a completed perturbation
allows a caught Rust panic to count. The benchmark omits these hooks.

### Implementation and scaffolding line counts

| Scope | Lines |
|---|---:|
| Rust reference, probes, generated comparisons, packer, Debug table and benchmark | 2118 |
| Rust adapter bodies | 886 |
| Adapter installer and suite runner | 219 |
| Python gate, replay generator, owner join and mutations | 852 |
| K ABI bridges | 724 |
| K persistent owner | 136 |
| K differential helpers and graph tests | 1674 |
| Node Wasm replay and mutation checks | 103 |

Counts exclude generated bindings, vectors, the shell entry point
and the unchanged snapshot 007 helper and lead-owned services. The six local K files in
SOURCES total 1,223 lines. The persistent owner is specific to the
native overlay. Scaffolding earns no source credit.
