# Design lowering

This group owns the six theme sources listed in coverage.csv. The table
defines the target interface. The ledger distinguishes implemented paths
from pending work. The joined library uses the lead's types.lsrk and
sources.txt order. External syntax and Forma inputs borrow one generation.

| Rust path or item | K counterpart | State and lifetime |
|---|---|---|
| packages::banded (package_band_line), band, span | cl_package_band_line, cl_theme_packages_band, cl_theme_packages_span | Pure projections over borrowed package source IDs |
| packages::unband (package_unband), namespace | cl_package_unband, cl_theme_packages_namespace | Caller lends text and output storage. K publishes the byte count or refuses |
| packages::LINE, BASE, merge, references, Lowerer::{package_references, design} | CL_DESIGN_LINE, cl_theme_packages_base, cl_theme_packages_merge, cl_theme_packages_references, cl_theme_package_references, cl_theme_design | Job owns ordered token, icon, package and refusal rows through folding |
| vocab (forma_vocab), vocab_ref | cl_forma_vocab, cl_theme_vocab | Read-only vocabulary. Job owns materialized output |
| ThemeEntry, Origin, Profiled | ClThemeEntry, ClThemeOrigin, ClProfiled | Job owns names, roles, slices, kinds, spans and profile substitutions |
| kernel_kind, role_named, Lowerer::{declare_theme, push} | cl_theme_kernel_kind, cl_theme_role_named, cl_declare_theme, cl_theme_push | Job owns scope and ordered diagnostics. Transfer retained plan rows to builder |
| overridden_roles, shown_errors, bind_axes, mode_pins, set_mode_args, check_pins | cl_theme_ followed by Rust name | Job lends roles and axes. K selects first refusal and span |
| lint_folding, lint_scope, lint_scope_folded, theme_decl, inline_design, stand_in_profiles | cl_theme_ followed by Rust name | Lint job owns temporary design, folding and scope |
| measure_values, measure_written, measure_named, number_tokens, motion_tokens, leaves, names_measures, measure_row, token_error | cl_theme_ followed by Rust name | Borrow scope through return. Diagnostic owner retains selected error |
| bind::{fold, profiles, bind, Lowering} | cl_theme_fold, cl_theme_profiles, cl_theme_bind, ClLowering | Job owns retry list, profile queue, folded entries and sink |
| Refusals::{push, span}, Sink::{said, plan, stacks, cx} | cl_theme_push, cl_theme_token_span, cl_theme_said, cl_theme_plan, cl_theme_stacks, edit ClLowerCx | Explicit job storage replaces trait dispatch |
| retained::{DesignScan, scan} | ClDesignScan, cl_theme_retained_scan | Consume offered scan once. Capture owns declared fonts, views, carried rows, read and grouped rows until release |
| scan::{Synthetic, Said, Read} | ClSynthetic, ClScanSaid, ClRead | Job owns literal occurrences, roots, folded names, computed flags and leftovers |
| Read::{of_lite, of, bind} | cl_theme_scan_lite, cl_theme_scan, cl_theme_scan_bind | Read owns unbound literals, bound result owns new candidates and words |
| scan::{colour_codec, words, literal_leaves, stmts, dotted_name, literal_word} | cl_theme_scan_ followed by Rust name | Scratch belongs to one traversal. Occurrences retain original spans |
| scheme::one_scheme_tokens | cl_theme_one_scheme_tokens | Private closure of fixed aliases. Publish app names in fold order |

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN and RUST_TREE set. Run `bash check.sh bench` for
paired measurements of package line diagnostics. Measure elapsed time
per equal batch and peak process RSS, alternating order. No parity claim.
