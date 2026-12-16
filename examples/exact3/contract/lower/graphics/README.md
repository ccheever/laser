# Contract lowering · graphics

The interfaces below belong to the graphics group of [the lowering plan](../PLAN.md).
The six paths in coverage.csv track implementation and evidence separately.
All Rust entries are crate-private. The Rust caller owns the syntax generation,
the job and the published Plan. A synchronous K call borrows UTF-8 bytes and
indices into that generation and stages output in disjoint caller storage.
The caller discards unpublished output on capacity failure and retries with
fresh space. No borrowed pointers survive return.

| Rust item | K entry | State and publication |
|---|---|---|
| svg::FE | CL_GRAPHICS_FE | K immutable tag order |
| svg::is_element, in_svg | cl_svg_is_element, cl_svg_in_svg | K membership, caller supplies enclosing depth and parent |
| svg::is_length_prop, svg_only_prop | cl_svg_is_length_prop, cl_svg_only_prop | K property tables and tag target |
| svg::refused_tag | cl_svg_refused_tag | K selects refusal text |
| Lowerer::declare_keyframes | cl_svg_declare_keyframes | K builds CSS and errors, builder publishes successful names and properties |
| Lowerer::check_svg, svg::check_svg_with, check_svg_content | cl_svg, cl_svg_checks, cl_svg_content_error, cl_svg_length, cl_svg_motion | K selects first placement, length or motion error in visit order |
| Lowerer::compose_animation | cl_svg_compose_animation | K stages replacement and retained rows |
| svg::coerce_lengths, check_authored_names | cl_svg_coerce_lengths, cl_svg_check_authored_names | K selects internal spellings, conversions and first conflict |
| svg::animation_reason | cl_svg_animation_reason | K motion refusal selection |
| svg::plain_svg, constant_children | cl_svg_plain, cl_svg_constant_children | K owns walk, eligible branches and limit ordering, caller owns fold memo |
| svg::hoist::hoist_conditional_svg and re-export | cl_svg_hoist | K stages the distributed tree and counts arms, caller materializes syntax using original row IDs |
| symbols::role_by_apple_name | cl_symbols_apple | K static role directory |
| symbols::roles, constant, literals | cl_symbols, cl_symbols_constant, cl_symbols_literals | K walks expressions, emits replacements and icon use, assets retains used names |
| symbols::image_source, aliases, check | cl_symbols (modes 1 and 2), cl_symbols_aliases, cl_symbols_check | K orders alias and platform warnings separately and selects first invalid role |
| symbols::ink::symbol_ink and re-export | cl_symbols_ink | K selects ordered currentcolor and guarded replacement expressions with original spans |
| symbols::tint::symbol, tinted, tints and re-export | cl_symbols_symbol, cl_symbols_tinted, cl_symbols_tint | K classifies sources and owns native-face, place and warning state |

## Running the check

Run `bash check.sh` from this directory with LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR and LASER_CACHE_DIR set.
Use the pinned Rust toolchain and an offline Cargo cache. The test tools
are Python 3, Node, the host C linker, Rust and the Laser toolchain.
Kmutate is needed for changed inputs or an explicit resweep. Use an
external target directory. The script writes output under
`$CARGO_TARGET_DIR/graphics`, including fresh `evidence.json`, Rust
captures, generated tests, bindings and logs. The lead stages the group
without evidence and collects a fresh copy in that empty slot. Existing
checkout files are never overwritten.

* `bash check.sh library` builds and verifies K without RUST_TREE.
* `quick` compares K with the stored answers on the three native arms.
  `portable` also checks the Wasm build with Node.
* The default regenerates both sets of answers from Rust, checks all
  nine libm files against the latest published base, checks the pinned
  mutation results, runs two live K mutations and runs integration.
  `oracle/trials.tsv` stores the compiler used for each trial and a
  digest of the implementation plus its focused K helpers and tests,
  including the embedded vectors. Changed digests trigger three new
  trials per file. `bash check.sh resweep` forces all sampled mutations.
* `bash check.sh bench` writes `baseline.txt` in the output directory.
  It alternates Rust and K classification over the same tag corpus
  and captures process peak RSS. Then `python3 -B oracle/rss.py` writes
  `rss.tsv` for six pairs with one process per arm.

The harness has 1,468 Rust lines, 706 Python lines, 462 K test lines
and 12 JavaScript lines. The adapter adds 1,388 Rust and 52 Python lines.
These counts exclude generated bindings, committed vectors, the shell
launcher and all production credit.

## Conditional projection

`cl_svg_plain`, `cl_svg_constant_children` and `cl_svg_hoist` share
a preorder of six u32 words per node (kind, exclusive end, else start,
tag start, tag length, when tag). An element is 1, a when 2, other
nodes 0. The caller lends a complete tree, tag bytes and owner tags.
K visits only eligible conditions and requests one missing decision
by occurrence. The caller supplies dynamic, yes, no, visits, depth or
bytes (1–6) and retains that reply for the walk. A request never
consumes a second charge for a known occurrence. Results use a count
of following words, then node/limit pairs for folding, or prefix
instructions for hoisting. A branch (1, node) has two subtrees. A leaf
(0, count, nodes…) wraps a nonempty list in the source SVG. A zero
count omits the wrapper. Discard scratch on any incomplete result.

## Rows, keyframes and symbols

* `cl_svg` returns the first placement action for one attribute. The caller
  services length and motion requests before advancing. `cl_svg_checks`
  orders name checks before timeline or exit checks. `cl_svg_each_literal`
  and `cl_svg_length` use four-word preorder expressions, with kind,
  exclusive word end and byte range. K owns the binding search, shadowing,
  fragment stack and visit credit. The shared styles evaluator supplies
  the folds. Source indices recover the original spans.
* `cl_svg_frame_duplicate` checks previously published declarations.
  `cl_svg_frames` takes exclusive selector and attribute counts, resolves
  tokens, and emits CSS or ordered diagnostic triples. `cl_svg_declare_keyframes`
  parses CSS into 160 frame words, 13,056 value words and variable curve
  storage, all f64. Errors use the high mask bit. On success the lowerer
  publishes the returned CSS and converts the property mask into its
  existing job directory. A failed declaration reserves no name.
* `cl_svg_compose_animation` consumes six words per attribute. Each row
  has a name range, projected expression kind, value range and written
  bit. The result has a status in its high word and byte count in its low
  word. Zero means unchanged, one literal, two template and larger codes
  give the failing row plus three. K selects retained rows, first longhand,
  reduced-motion wrapper, written bit and eight text or expression commands.
  `cl_svg_unset_as` emits reverse preorder commands for filling unset arms.
  The adapter attaches spans and constructs the resulting Contract AST.
* `cl_symbols` consumes result expressions and an ordered icon and target
  catalogue. The three modes return rewrite operations and icon-use events,
  alias and platform warnings, or a first refusal. K uses the shared symbol
  directory. Rust keeps the static lifetime of schema strings, applies
  published events to the job, and materializes AST variants and errors.
  `cl_symbols_ink` emits two words per attribute. `cl_symbols_tint`
  uses three scratch words per node, then three words per diagnostic plus
  its bytes. The parameters service displays the final message.

The host supplies disjoint scratch and owns its lifetime. K allocates
ranges in that storage, validates projections, chooses results and records
progress. A short variable output signals retry with CL_NONE or all ones
in both words. Callers must provide well-formed syntax, valid UTF-8 and
the stated fixed storage. The standalone test adapter redirects the
constant dependency separately. The combined adapter can call
`oracle/adapter/install.py` with the original scratch `src` directory
and let styles install its own service.

## Integration runs

The two complete suites are `contract-lower` and `exact-core-eval`.
The check also runs the explorer's `findings` target. Each suite
must return from K `in_svg`. The harness adds private Rust reference
modules and probes only after those ordinary Cargo runs. The generated
binding wrappers then record successful K returns for all 31 adapter
entries. A fresh process skips each entry in turn and returns its
default value. The comparison must detect the skip.

The last pass uses seed 1254 and one million iterations. Each compares
SVG predicates, placement, length parsing and conversion, animation
grammar and longhands, motion checks, keyframe CSS and symbol processing
with the original Rust helpers. The runner reports the first difference
with the input and compares public messages, spans and ordered results.
Numeric payloads in the conversion tests use bits, including signed
zero. NaNs compare by class. The byte-boundary probes cover all 256
single bytes, including invalid UTF-8, before the string comparisons.
The separate
command `bash check.sh explore` runs the entire extra explorer suite
with its normal Cargo exit status. Its six census failures also occur
on the pinned Rust tree. See [the study](research.md).
