# Layout warning visitors

The diagnostics job lends one checked syntax generation, including spans,
ordered attribute occurrences and any type, tag and style service results.
K owns the temporary indices, traversal, candidate selection, deduplication
and diagnostic bytes. The caller publishes the returned prefix once and
keeps the original source generation alive through the synchronous call.
Capacity refusal publishes nothing. Retry with fresh scratch. Traps discard
all unpublished state. No visitor suspends.

| Rust module and visible item | K operation | Private state owned by K |
|---|---|---|
| line_height::IMPLAUSIBLE | CL_WL_IMPLAUSIBLE | Inclusive multiplier threshold |
| line_height::multiplier | cl_warnings_line_height | Literal choice traversal and decimal rendering |
| width::rows | cl_warnings_width_rows | Class lookup and ordered row IDs |
| width::last | cl_warnings_width_last | Last matching occurrence |
| width::horizontal_flex | cl_warnings_horizontal_flex | Defaults and tri-state axis |
| width::width_padding | cl_warnings_width | Parent fill, list context, side overrides and seen spans |
| width::text_px_width | cl_warnings_text_px_width | Font context, scaling descendants and binding width |
| container::flex_on_block | cl_warnings_container | Effective container, ordered property set and repair |
| fixed_beside::fixed_beside | cl_warnings_fixed_beside | Scroll candidates, control summaries and prior spans |
| scroll_bound::scroll_grows | cl_warnings_scroll_bound | Definite height, navigation roots and wrapper runs |
| geometry::unnamed | cl_warnings_geometry | Shadowing, read order, view IDs and spelling candidates |
| rows::row_lookup | cl_warnings_rows | Outer tables, region ownership, key reads and holding styles |
| rows::own_list::own_list | cl_warnings_own_list | Scoped paths and bounded receiver propagation |
| transform::owners | cl_warnings_transform | Target ancestors, local reads, branch choices and repeated rows |
| transform_drag::rows | cl_wl_drag_order | Class and direct attribute ordering |
| transform_drag::check | cl_warnings_transform_drag | Path, static style knowledge and ordered unique repairs |

## Calling the visitors

`cl_warnings_layout(d, op, edit o)` is the checked entry for the joined
module and the only group export. All integers below are little endian.
The caller lends disjoint slices of at most 32-bit length. It supplies
typed syntax with valid tags and service rows. The boundary checks the
preorder intervals, parent links, text bounds and UTF-8. A successful
return is the length to publish. `CL_NONE` discards scratch and requests
more space. `CL_NONE-1` rejects a malformed projection or operation.
All arenas and intermediate choices die at return.

A generation starts with 48-byte rows followed by the string pool.
A row has twelve u32 words in order. These hold the kind, exclusive
subtree end, parent, absolute text offset, byte length, line, column,
end column, source, occurrence ordinal and two payloads. The zero row
describes the entire forest. Zero is also the absent child ID. Numeric
payloads retain the low and high words of f64. The parent of an arm
owns its tag and its syntax children follow the arm's binding names.
Rows for declarations precede views. Attribute order and duplicates
matter. The caller preserves the original references and spans.

| Operation | Input | Reply |
|---|---|---|
| 1 | Attributes | Multiplier diagnostics |
| 2, 3, 4 | Styles and views | Width, container or scroll diagnostics |
| 5 | Route with children and prior warning sites | Fixed-beside diagnostics |
| 6 | Action roots, function names and view | Geometry diagnostics |
| 7 | Styles, view and lowered text-style entries | Text-width diagnostics |
| 8 | Checked tables, functions, types, owners and view | Lookup, own-list then key diagnostics |
| 11 | Checked owners, styles and view | Competing owner diagnostics |
| 12 | Initial kernel properties and view with class and setter replies | Path repairs |
| 13 | Display and direction defaults and attributes | One byte for unknown, false or true, numbered from zero |
| 14 | Style rows and direct attributes | One known byte followed by borrowed u32 ordinals |
| 15 | Name and ordered attribute references | Empty or one u32 ordinal |
| 16 | Direct and inherited attribute names and ordinals | Ordered u32 ordinals for style services |

Each diagnostic holds its inclusive byte size, code, the four span
words and source occurrence ID, then its UTF-8 message. Codes index the
stable diagnostic names in `oracle/adapter/projection.rs`. The ABI
adapter recovers the original occurrence from its generation. The Rust
answers in `oracle/vectors.tsv` omit the private occurrence word. Replay
compares the other fields and verifies the returned occurrence's span.
Each line stores the decimal operation, hex input and hex Rust result
separated by tabs. A dash denotes an empty result.

The hosted projection supplies existing producer outputs. These include
syntax children and scopes, inferred types and references, theme scan
roots, metadata, handler lookup, class resolution, grouped and transformed
style rows, components of shorthands, dimension parsing, kernel defaults
and independent setter responses. K decides which responses are effective,
handles unknowns and masks, computes lexical identities and publishes the
ordered diagnostics. The Rust caller retains its owned syntax and output
vector.

For a drag target the adapter asks operation 16 for an ordering. It
borrows those attributes to call the grouped and box services. Operation
12 gets both raw (75) and available boxed (76) sequences. Each attribute
(77) carries the state lookup and shorthand result, with child rows for
expanded properties (72), fallback tags (73) and state tags (74). K
chooses the sequence, applies defaults (71), chooses the property rows,
then processes states last. See NOTES.md for the handoff to full K lowering.

## Verification

Run `./check.sh` with `LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`,
`CARGO_TARGET_DIR`, `RUST_TREE`, `RUSTUP_TOOLCHAIN`, `K_PIN` and
`EXACT3_PIN` from the port environment. Point `RUST_TREE` at the pinned
workspace. The script works on private copies under the target directory.
It compares the live harvest with the committed table, runs native,
sanitizer, Pilot and Wasm replay, checks deliberate faults, then links
the generated static library and Rust bindings in place of the ten
modules. Cargo runs offline and locked. Leave the Rust source unset
for `./check.sh k`, which uses the committed vectors and K.

Fresh evidence is in `$CARGO_TARGET_DIR/warning_layout/gate/evidence.json`.
A checkout keeps its committed copy until the author publishes a new
one. The lead explicitly removes the evidence in a disposable stage,
where the check also creates the missing file. The join checks each
of its five shared base modules against the newest published snapshot.

The single byte entry point consumes projections of typed syntax. In
the reference build, `oracle/generated.rs` generates a million choices
and attributes, comparing full diagnostics with Rust's multiplier.
Another million inputs corrupt structural fields or UTF-8. These test
private refusals, since the Rust visitors receive typed values. The
decimal reader gets a million generated tokens against Rust parsing.
NaNs compare by class and every other float by bits, including signed
zeros. See the run's seed and actual counts under `rung2.generated`.

The reference tests also include `oracle/readers.rs`. They compare a
million cases per remaining operation, including reference ordinals,
and time four border sizes. Run `./check.sh readers` to isolate them.
See `rung2.readers` and the scratch file `readers.txt`.

Use `./check.sh replay` for three-arm replay, `./check.sh faults` for
the deliberate changes and `./check.sh mutate` for four seeded
kmutate trials per implementation file. The mutation driver runs in the copied group
and borrows only the shared join and foundation from its parent.
`./check.sh integration` runs the adapter tests, contract-lower, exact-core-eval
and the fixed_beside and transform_binding modules of the contract CLI.
After a full run, `python3 oracle/reached.py` traces the committed
vectors through a separate scratch build of the emitted C with entry
counters. This audit leaves the checked library untouched.

`./check.sh bench` prints raw paired samples. Each benchmark process
checks both answers before timing one implementation. The memory
measurement uses GNU time on Linux and converts BSD time's byte count
on macOS to KiB. See research.md for the workload and limitations.

## Size

The 15 implementation files contain 2,575 lines of K, excluding the
unchanged vendors. The 1,097 adapter lines comprise 176 lines of Rust
forwarding and ABI checks, 784 of Rust projection and 137 of staging
Python. Other scaffolding totals 2,597 lines. This includes 1,927 lines
of Rust capture and input construction, 37 of Rust timing, 567 of Python,
43 of K helpers, 12 of Wasm execution JavaScript and 11 of shell. Counts
exclude data tables, documentation and generated outputs. No scaffolding
contributes to coverage.
