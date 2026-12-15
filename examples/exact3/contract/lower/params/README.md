# Contract lowering · parameters

This is the params group of [contract-lower](../PLAN.md). The table fixes
the interface before implementation. See coverage.csv for what runs.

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
| `params::Resolver::lines` | `cl_params_resolver_lines` | Resolver borrows parameter rows and owns lookup indices |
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
| `params::entry_errors` | `cl_params_entry_errors` | Job token rows and diagnostic map |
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
| `params::unknown` | `cl_params_unknown` | Job token rows and diagnostic map |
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
