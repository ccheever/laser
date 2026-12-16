# Contract lowering · parameters

This is the params group of [contract-lower](../PLAN.md). The table fixes
the interface before implementation. See coverage.csv for what runs.

## What runs

All five source rows are partial. The interface table below describes
the intended public surface. Only the group functions in sources.txt are
implemented. K operates on projected trees, handles and borrowed text.
Rust still traverses the source AST to supply them. Coverage follows the Rust
file containing the replaced operation. See research.md for test limits.

| File | K owns | Rust still owns |
|---|---|---|
| params.rs | File parameter and design order, materialized parameter edits and dial readers, shared checked token and icon indexes, first override and written span selection, probe namespace, table handles and last replacement per line, component identity choice and name construction, collision ordinals, indexed diagnostic spelling, fold ownership, attributes and numbers, indexed and scalar resolution, design metadata and default rewrites, written-range dependency closure and batch retries, stable finding order, first lines, unknown and duplicate messages | Design parsing and parameter layout, syntax payload conversion, package and profile integration, typed checked fold results, converting ordinals into original spans |
| params/rewrite.rs | Shared source callback order, component references and unknown-name diagnostics, expression branch classification and style edit commits, scoped occurrence lookup, inherited value and quote context, original class spans and raw attributes, sole owners, expanded reads, word, quote, escape and hole scanning, substitution and unknown offsets, transitive marks from reached text and defaults, scope messages, symbol sources and grouped style owners | AST projection, class spellings, argument scope, editing syntax and final errors |
| motion.rs | Parent-local row selection and staged attribute publication, package merge, first-tuple timing name table, expression edits and ordered sites for projected attributes and arguments, design requests and reuse, postorder site publication IDs, helper literal dispatch, row membership, folded literals, template edits, quoted holes, ordered token sites, layout messages, fold choice and result filtering | Forma calls, helper expression traversal, style and keyframe walks, syntax writes and conversion of site handles |
| scale.rs | Shared declarations and typed tuple batches, nine base names and measurements, CSS alternatives, per-column substitution, shadow splitting and reassembly, px rendering, request classification, distinct expansion, kernel column names, length evaluation, box and text shadow checks, first failure, refusal text and first tuple placement | Live LowerCx name storage and standalone column iteration |
| var_tokens.rs | File names, authored span index, physical row candidates, element attribute publication, package precedence and source bands, first-tuple kinds, checked handle validation, literal traversal and carried edit commits, cache transitions, original literal membership and carried selection, declaration zip and hiding, call names and owner scanners, whole variable, text rewrite and fallback order, template completion, warning, kind-filtered lists and refusal text | FileTokens storage and lazy initialization, design parsing and checking, AST and span projection, role validation, callback payloads, fallback filtering and checked-root publication |

The synchronous projection borrows checked input and disjoint scratch.
K validates the table, reserves offsets and selects result prefixes.
Rust supplies backing memory and maps ranges into the caller's objects.
A pair is two little-endian u32 byte lengths followed by the key and
value, both UTF-8. The resolver uses the reserved value length
CL_NONE with no value payload for standalone identities. A value
length of zero is an empty token. The source table, derived offsets and any resolver
index form one generation. Never pair slots with a different table.
The resolver uses linear probing with distinct full, short, owner and
token keys. The first declaration of a token wins. See NOTES.md for
sizing, domains and entry record details.

The 40 group implementations in sources.txt total 3,567 lines.
The six shared num files in vendor.txt add 941 lines. The lead
supplies the foundation, Forma and contract modules, design,
occurrences, expansion, classes, syntax_index, facts, source_map, cli_params, param_ranges, param_folded, file_tokens,
element_attrs, param_visit, scale_batch, frame_names and timing_sites.
The standalone join takes the reachable tag, spelling, inheritance and
syntax operations and only the timing loader from the graphics module.
The standalone and aggregate flat builds use vendor/kernel_flat.lsrk.
Regenerate it with python3 -B oracle/style.py after updating
vendor/kernel_api.lsrk from kernel/style/shared/vendor.py with the
resolve, scale and shadows entries. The separate consumer imports that bundle
unchanged. The full check compares the flat projection and exercises
the actual imports in 37 sibling tests.

The four Rust drivers have 2,985 lines and the adapter Rust files
3,064. The adapter Python scripts have 475 lines and the other Python
scripts 978. The K tests have additional mutation guards in oracle/edge_tests.lsrk and five separate reproducers.
There are 780 fixed vector records. Generated checks, joined sources
and ABI files go to CARGO_TARGET_DIR.

The runtime manifest checks actual ABI calls. Physical row selection
now calls cl_motion_is_row inside cl_file_token_kinds. The lower
suite must reach cl_var_tokens_candidates. A direct test requires
duration then easing for animation. The generated check still
guards the separate motion row ABI and the three primitive scale
queries in raw_scale.rs. The production tuple paths use cl_scale_tuples.

## Reproduction

Source the lane environment in each shell. Use compiler 3214567e
or a compatible version with test report version 2. A clean checkout can source
the shared env.sh with the pinned compiler, checker, toolchain and
Exact3 base. RUST_TREE overrides EXACT3_BASE. Without explicit target
and cache directories the script uses temporary storage. Cargo requires
the populated offline cache. Set CARGO_HOME in the calling environment
when using a private cache. CL_FIXTURE_ROOT defaults to the original
TMPDIR or the parent of the build output. It should be outside a path
component named target because a CLI fixture tests that distinction.
The check verifies the shared base copies against the latest published
snapshot and the six numeric sources against the shared num package.
NaN comparisons use class. Other results preserve bits including the
sign of zero.

* `./check.sh` builds the unchanged release oracle, compares regenerated
  vectors byte for byte, verifies and builds K, runs all three test
  engines, checks seeded faults, runs Wasm with Node and uses the
  generated ABI in a scratch copy of the tree. The unmodified
  suites are contract-lower, exact-core-eval, exact-engine-origin and
  the extra contract CLI. The origin run requires a populated offline
  Cargo cache for all platforms checked by device_graph.
  A failed extra suite also returns nonzero. See evidence.json for
  separate counts and failures and REPORT.md for the control run.
* `python3 -B oracle/adapter/supplement.py` uses the preserved overlay
  for a focused CLI comparison and the direct explore-engine dependent.
  It retains both results under CARGO_TARGET_DIR/cl_params/supplement.json
  and exits nonzero on failure. With --collections the driver runs the
  same focus and the full exact-engine-origin and exact-partition-writer
  suites, saving receipts to collections.json beside supplement.json.
  Use --origin for the complete exact-engine-origin run alone. It
  requires successful motion row and scale value calls in both that
  suite and contract-lower and records the source and library hashes
  in origin.json. Use a populated offline cache for every Cargo.lock
  platform because device_graph checks the whole dependency graph.
  With --session the same driver runs
  the additional exact-session dependent and writes session.json.
  For this lane on macOS, use a short absolute spelling for sockets.
  From the group directory after the full check, with an unused alias,
  run the following. Keep the alias for the control in research.md,
  then unlink it. All temporary data stays under scratch.

  ```sh
  ln -s "$LANE_ROOT/scratch" "$LANE_ROOT/tmp" || exit 1
  export CARGO_HOME="$LANE_ROOT/scratch/cargo" TMPDIR="$LANE_ROOT/scratch"
  export CL_SESSION_TMP="$LANE_ROOT/tmp"
  python3 -B oracle/adapter/supplement.py --session
  ```
* `./check.sh generated` compares 57 result groups over one million
  seeded iterations, validates Unicode whitespace and requires all
  86 early-return faults at the generated ABI to fail. A separate
  inventory checks all 88 forwarding sites. Each ABI entry must also
  report a successful call before the generated run can finish.
  Controls corrupt a token name and each of 36 shared-service
  answers after the call. Ignoring a changed result fails the check.
  The main check includes this step. Selection cases use projections
  of the Rust rules. See research.md for the precise boundaries.
* `python3 -B oracle/mixed.py` after a full check reuses its native
  build for a separate differential probe. It tests 20,000 sets of
  declarations with 42 queries each, including empty and repeated
  spellings. It also checks 100,000 scale strings and ten depth and length
  cases up to 100,000 repetitions. It also compares 10,000 expression
  edits and motion walks, 2,500 carried views and 5,000 designs before
  layout against the original private Rust functions. An additional
  1,000 written-range designs and 1,000 metadata designs compare
  complete diagnostics, spans and token records with Rust. Both walks use
  the same two-name style fixture. These probes run separately from
  the generated comparison groups.
* `./check.sh replay` runs the committed K tests and vectors.
  `./check.sh library` builds the static library and ABI in
  CARGO_TARGET_DIR/cl_params_library. Neither mode reads Rust.
  `./check.sh harvest` replaces the vectors from the oracle.
  `./check.sh bench` measures optimized token names in alternating order
  and checks indexed tables at 1,000 and 2,000 declarations. It compares
  one-shot display output at 2,000, 20,000 and 100,000 names.
* `./oracle/mutations.sh` samples 40 changes per group file with
  seed 1245. Each trial builds against the lead's same foundation.
  Each copy executes the K tests and the additional invalid-document
  guards in oracle/document_bounds.lsrk with laser run. Future trials also
  include the short-loan tests in oracle/edge_tests.lsrk. The CL_TIMEOUT deadline (15 seconds by default)
  classifies nontermination separately from a refused mutation.
  Reports under CARGO_TARGET_DIR/cl_params_mutations are separate from the
  behavior-specific mutations in check.sh. The latest incremental
  run selected written and metadata with CL_TIMEOUT=65.
* `python3 -B oracle/join.py` writes the production module from the
  K checkout alone. Pass --body for the lead's aggregate.

## Planned interfaces

The caller lends one checked syntax and design generation and disjoint
scratch slices. K owns cursor movement, name decisions, edits and failure.
A successful return publishes only the indicated prefix to the job.
Discard scratch on capacity refusal and retry with fresh space. A trap
discards the entire unpublished job. The entry job releases the generation
and owns retained lists, diagnostics and the new syntax after publication.
Indices and lengths are u32, byte totals u64. No loan survives a call.
Shared records come from ../types.lsrk once, in the lead's build order.

| Rust | K | Owner |
|---|---|---|
| `mod motion` | `cl_motion_*` | Job motion values and ordered sites |
| `mod params` | `cl_params_*` | Job token rows and diagnostic map |
| `mod var_tokens` | `cl_var_tokens_*` | Job declaration cache, refusals and fallback spans |
| `motion::Site` | `ClMotionSite` | Job motion values and ordered sites |
| `motion::Site.{span, attr, component, tokens}` | `ClMotionSite.{span, attr, component, tokens}` | Job motion values and ordered sites |
| `motion::substitute` | `cl_motion_substitute` | Job motion values and ordered sites |
| `motion::tokens` | `cl_motion_tokens` | Job motion values and ordered sites |
| `motion::tokens_and_var_tokens` | `cl_motion_tokens_and_var_tokens` | Job declaration cache, refusals and fallback spans |
| `params::Folded` | `ClFolded` | Fold pass borrows checked values and owns indices |
| `params::Folded::new` | `cl_params_folded_new` | Fold pass borrows checked values and owns indices |
| `params::LINE` | `CL_PARAMS_LINE` | K constant |
| `params::Owned` | `ClOwned` | Rewrite pass, style owners and use marks |
| `params::PREFIX` | `CL_PARAMS_PREFIX` | K constant |
| `params::ParamToken` | `ClParamToken` | Job token rows and diagnostic map |
| `params::ParamToken.{token, full, identity, param, package, root}` | `ClParamToken.{token, full, identity, param, package, root}` | Job token rows and diagnostic map |
| `params::Resolver` | `ClResolver` | Resolver borrows parameter rows and owns lookup indices |
| `params::Resolver::lines` | `cl_params_entries (first rows)` | Resolver borrows parameter rows and owns lookup indices |
| `params::Resolver::names_a_param` | `cl_params_resolver_names_a_param` | Resolver borrows parameter rows and owns lookup indices |
| `params::Resolver::new` | `cl_params_resolver_new` | Resolver borrows parameter rows and owns lookup indices |
| `params::Resolver::resolve` | `cl_params_resolver_resolve` | Resolver borrows parameter rows and owns lookup indices |
| `params::Shown` | `ClShown` | Job token rows and diagnostic map |
| `params::Shown::new` | `cl_params_shown_new` | Job token rows and diagnostic map |
| `params::Shown::text` | `cl_params_shown_text` | Job token rows and diagnostic map |
| `params::add_to` | `cl_params_add_to` | Job token rows and diagnostic map |
| `params::collisions` | `cl_params_collisions` | Job token rows and diagnostic map |
| `params::declared` | `cl_params_declared` | Job token rows and diagnostic map |
| `params::design_tokens` | `cl_params_metadata` | Job token rows and diagnostic map |
| `params::entry_errors` | `cl_params_entries (codes 3 and 4)` | Job token rows and diagnostic map |
| `params::escaped` | `cl_params_escaped` | Rewrite pass, style owners and use marks |
| `params::folded` | `cl_params_folded` | Fold pass borrows checked values and owns indices |
| `params::folded_in` | `cl_params_sites, cl_params_checked, cl_params_pick (projection)` | Fold pass borrows checked values and owns indices |
| `params::folds` | `cl_params_folds` | Fold pass borrows checked values and owns indices |
| `params::full_name` | `cl_params_full_name` | Job token rows and diagnostic map |
| `params::identities` | `cl_params_identities` | Job token rows and diagnostic map |
| `params::number` | `cl_params_number` | Job token rows and diagnostic map |
| `params::owned` | `cl_params_owned` | Rewrite pass, style owners and use marks |
| `params::range` | `cl_params_range` | Job token rows and diagnostic map |
| `params::resolve` | `cl_params_resolve` | Resolver borrows parameter rows and owns lookup indices |
| `params::rewrite` | `cl_params_rewrite` | Rewrite pass, style owners and use marks |
| `params::shown` | `cl_params_shown` | Job token rows and diagnostic map |
| `params::token_name` | `cl_params_token_name` | Job token rows and diagnostic map |
| `params::tokens` | `cl_params_tokens` | Job token rows and diagnostic map |
| `params::unknown` | `cl_params_entries (code 1)` | Job token rows and diagnostic map |
| `params::unused` | `cl_params_unused` | Rewrite pass, style owners and use marks |
| `params::written_ranges` | `cl_params_written and cl_params_findings` | Job token rows and diagnostic map |
| `var_tokens::Rewritten` | `ClRewritten` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Rewritten.{refused, fallbacks}` | `ClRewritten.{refused, fallbacks}` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens` | `ClTokens` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens::from_parsed` | `cl_var_tokens_names and cl_var_tokens_tokens_from_parsed` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens::of` | `cl_var_tokens_tokens_of` | Job declaration cache, refusals and fallback spans |
| `var_tokens::fallback_warning` | `cl_var_tokens_fallback_warning` | Job declaration cache, refusals and fallback spans |
| `var_tokens::rewrite` | `cl_var_tokens_rewrite` | Rewrite pass, style owners and use marks |
| `var_tokens::whole_var` | `cl_var_tokens_whole_var` | Job declaration cache, refusals and fallback spans |
| params::reached, Shown::local | cl_params_reached, cl_params_shown_text with local set | Job scope diagnostics and local spelling |
| var_tokens::Noted, note, FileTokens, new, carried_rows | ClNoted, cl_var_tokens_note, ClFileTokens, cl_var_tokens_file_new, cl_var_tokens_carried_rows | Job lazy snapshots |
| var_tokens::carry_view, carry, write_names, carried, host_property, reads_owner | cl_var_tokens_ followed by Rust name | Carry pass and job notes |
| scale::declare, values, columns, unfolded, shadow_columns, refusal, ranged, px, expanded, place, sizes, UNFOLDED | cl_scale_ followed by Rust name, CL_SCALE_UNFOLDED | Job scale declarations, pass column scratch |
| motion::is_row, helper_literal, folded, attrs, layout_property_refusal | cl_motion_ followed by Rust name | Motion pass uses borrowed input and publishes edits |

Run ./check.sh with the environment in PORTING.md, or ./check.sh bench
for paired optimized samples. The named workload is component identity
to token name. Compare elapsed time for identical batches with matching
output checksums and record peak process RSS. No parity claim.
