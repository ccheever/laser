# Contract lowering · parameters

This is the params group of [contract-lower](../PLAN.md). The table fixes
the interface before implementation. See coverage.csv for what runs.

## What runs

All five source rows are partial. The interface table below describes
the intended public surface. Only the group functions in sources.txt are
implemented. A function accepting a borrowed text, ordered table or
column projection does no AST traversal. Coverage follows the Rust
file containing the replaced operation. See research.md for test limits.

| File | K owns | Rust still owns |
|---|---|---|
| params.rs | Component identity choice and name construction, collision ordinals, diagnostic spelling, attributes and numbers, indexed and scalar resolution, first lines, unknown and duplicate messages | Design parsing and construction, metadata conversion, package and profile integration, cached Shown map, checked folds and range probes, converting ordinals into original spans |
| params/rewrite.rs | Word, quote, escape and hole scanning, substitution and unknown offsets, transitive marks from reached text and defaults | AST traversal, determining owners, style and argument scope, naming callback, editing syntax and final errors |
| motion.rs | Row membership, text edits, ordered token sites, layout messages, fold choice and result filtering | Forma calls, helper and expression visitor, style and keyframe walks, Site allocation and publication |
| scale.rs | Nine base names and measurements, CSS alternatives, px rendering, distinct expansion and first tuple placement | Declaration storage, expression evaluation, shadow codecs and refusal, conversion to column pairs |
| var_tokens.rs | Declaration zip and hiding, call and owner scanners, whole variable, text rewrite and fallback order, template completion and warning | Lazy file state, token acquisition, AST and carried row handling, role and kind candidates, row removal, refusal rendering and publication |

The synchronous projection borrows checked input and disjoint scratch.
K validates the table, reserves offsets and selects result prefixes.
Rust supplies backing memory and maps ranges into the caller's objects.
A pair is two little-endian u32 byte lengths followed by the key and
value, both UTF-8. The source table, derived offsets and any resolver
index form one generation. Never pair slots with a different table.
The resolver uses linear probing with distinct full, short, owner and
token keys. The first declaration of a token wins. See NOTES.md for
sizing, domains and entry record details.

The 13 group files contain 1,387 lines of production K. The six num
sources in vendor.txt contribute 854 unchanged lines in a standalone
join. The aggregate already has the same six files through its shared
vendor and the assets group. The --body join omits all six. Scaffolding is separate.
The Rust driver and benchmark total 1,031 lines, the Rust adapter 657
and its installer 143. The other Python scripts total 323 lines.
The K replay has 320 lines, the two shell scripts 24 and the Wasm
runner 13. The 534 vector records are data. Generated checks, joined
sources and ABI files live only below CARGO_TARGET_DIR.

## Reproduction

Source the lane environment in each shell. Elsewhere set LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE and
RUSTUP_TOOLCHAIN. Supply EXACT3_PIN for an exported source tree and
KPORT pointing at the deployment pin, or use Git checkouts.
Use the pinned toolchain and a populated offline Cargo cache.

* `./check.sh` builds the unchanged release oracle, compares regenerated
  vectors byte for byte, verifies and builds K, runs all three test
  engines, checks seeded faults, runs Wasm with Node and uses the
  generated ABI in a scratch copy of the tree. The three unmodified
  suites are contract-lower, exact-core-eval and the extra contract CLI.
  A failed extra suite also returns nonzero. See evidence.json for
  separate counts and failures and REPORT.md for the control run.
* `python3 -B oracle/adapter/supplement.py` uses the preserved overlay
  for a focused CLI comparison and the direct explore-engine dependent.
  It retains both results under CARGO_TARGET_DIR/cl_params/supplement.json
  and exits nonzero on failure. See research.md for the control command.
* `./check.sh replay` runs the committed K tests and vectors.
  `./check.sh harvest` replaces the vectors from the oracle.
  `./check.sh bench` measures optimized token names in alternating order.
* `./oracle/mutations.sh` samples four changes per group file with
  seed 1245. Each trial builds against the lead's same foundation.
  Reports under CARGO_TARGET_DIR/cl_params are separate from the
  behavior-specific mutations in check.sh.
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
| `params::design_tokens` | `cl_params_design_tokens` | Job token rows and diagnostic map |
| `params::entry_errors` | `cl_params_entries (codes 3 and 4)` | Job token rows and diagnostic map |
| `params::escaped` | `cl_params_escaped` | Rewrite pass, style owners and use marks |
| `params::folded` | `cl_params_folded` | Fold pass borrows checked values and owns indices |
| `params::folded_in` | `cl_params_folded_in` | Fold pass borrows checked values and owns indices |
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
| `params::written_ranges` | `cl_params_written_ranges` | Job token rows and diagnostic map |
| `var_tokens::Rewritten` | `ClRewritten` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Rewritten.{refused, fallbacks}` | `ClRewritten.{refused, fallbacks}` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens` | `ClTokens` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens::from_parsed` | `cl_var_tokens_tokens_from_parsed` | Job declaration cache, refusals and fallback spans |
| `var_tokens::Tokens::of` | `cl_var_tokens_tokens_of` | Job declaration cache, refusals and fallback spans |
| `var_tokens::fallback_warning` | `cl_var_tokens_fallback_warning` | Job declaration cache, refusals and fallback spans |
| `var_tokens::rewrite` | `cl_var_tokens_rewrite` | Rewrite pass, style owners and use marks |
| `var_tokens::whole_var` | `cl_var_tokens_whole_var` | Job declaration cache, refusals and fallback spans |
| params::reached, Shown::local | cl_params_reached, cl_params_shown_local | Job scope diagnostics and local spelling |
| var_tokens::Noted, note, FileTokens, new, carried_rows | ClNoted, cl_var_tokens_note, ClFileTokens, cl_var_tokens_file_new, cl_var_tokens_carried_rows | Job lazy snapshots |
| var_tokens::carry_view, carry, write_names, carried, host_property, reads_owner | cl_var_tokens_ followed by Rust name | Carry pass and job notes |
| scale::declare, values, columns, unfolded, shadow_columns, refusal, ranged, px, expanded, place, sizes, UNFOLDED | cl_scale_ followed by Rust name, CL_SCALE_UNFOLDED | Job scale declarations, pass column scratch |
| motion::is_row, helper_literal, folded, attrs, layout_property_refusal | cl_motion_ followed by Rust name | Motion pass uses borrowed input and publishes edits |

Run ./check.sh with the environment in PORTING.md, or ./check.sh bench
for paired optimized samples. The named workload is component identity
to token name. Compare elapsed time for identical batches with matching
output checksums and record peak process RSS. No parity claim.
