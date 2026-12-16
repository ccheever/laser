# Design lowering

This group owns the six theme sources listed in coverage.csv. The table
defines the target interface. The ledger distinguishes implemented paths
from pending work. The joined library uses the lead's types.lsrk and
sources.txt order. External syntax and Forma inputs borrow one generation.

| Rust path or item | K counterpart | State and lifetime |
|---|---|---|
| packages::banded (package_band_line), band, span | cl_package_band_line, cl_theme_banded, cl_theme_packages_band, cl_theme_packages_span | Pure projections over borrowed package source IDs |
| packages::unband (package_unband), namespace | cl_package_unband, cl_theme_packages_namespace | Caller lends text and output storage. K publishes the byte count or refuses |
| packages::LINE, BASE, merge, references, Lowerer::{package_references, design} | CL_DESIGN_LINE, cl_theme_packages_base, cl_theme_packages_merge, cl_theme_package_rows, cl_theme_document, cl_theme_packages_references, cl_theme_package_references, cl_theme_design | Job owns ordered token, icon, package and refusal rows through folding |
| vocab (forma_vocab), vocab_ref | cl_forma_vocab, cl_theme_vocab | Read-only vocabulary. Job owns materialized output |
| ThemeEntry, Origin, Profiled | ClThemeEntry, ClThemeStore, ClThemeOrigin, ClProfiled | Job owns names, roles, slices, kinds, spans and profile substitutions |
| kernel_kind, role_named, Lowerer::{declare_theme, push} | cl_theme_kernel_kind, cl_theme_role_named, cl_declare_theme, cl_theme_push | Job owns scope and ordered diagnostics. Transfer retained plan rows to builder |
| parses | cl_theme_color_read | Active thread lends profile names and limited mode for raw colors |
| overridden_roles, shown_errors, bind_axes, mode_pins, set_mode_args, check_pins | cl_theme_ followed by Rust name | Job lends roles and axes. K selects first refusal and span |
| lint_folding, lint_scope, lint_scope_folded, theme_decl, inline_design, stand_in_profiles | cl_theme_ followed by Rust name | Lint job owns temporary design, folding and scope |
| measure_values, measure_written, measure_named, number_tokens, motion_tokens, leaves, names_measures, measure_row, token_error | cl_theme_ followed by Rust name | Borrow scope through return. Diagnostic owner retains selected error |
| bind::{fold, profiles, bind, Lowering} | cl_theme_fold, cl_theme_profiles, cl_theme_entry_index, cl_theme_bind, cl_theme_scale_names, cl_theme_scale_tuples, ClLowering | Job owns retry list, profile queue, folded entries and sink |
| Refusals::{push, span}, Sink::{said, plan, stacks, cx} | cl_theme_push, cl_theme_location, cl_theme_token_span, cl_theme_said, cl_theme_plan, cl_theme_stacks, edit ClLowerCx | Explicit job storage replaces trait dispatch |
| retained::{DesignScan, scan} | ClDesignScan, cl_theme_retained_scan, cl_theme_declared_changed, cl_theme_retained_inputs, cl_theme_commit_scan | Consume offered scan once. Capture owns declared fonts, views, carried rows, read and grouped rows until release |
| scan::{Synthetic, Said, Read} | ClSynthetic, ClScanSaid, ClRead | Job owns literal occurrences, roots, folded names, computed flags and leftovers |
| Read::{of_lite, of, bind} | cl_theme_view_walk, cl_theme_class_rows, cl_theme_literal_owners, cl_theme_scan_read, cl_theme_role_rows, cl_theme_scan_fonts, cl_theme_scan_font_row, cl_theme_scan_ident | Read owns unbound literals, bound result owns new candidates and words |
| scan::{colour_codec, words, literal_leaves, stmts, dotted_name, literal_word} | cl_theme_scan_ followed by Rust name | Scratch belongs to one traversal. Occurrences retain original spans |
| scheme::one_scheme_tokens | cl_theme_scheme_job | Private closure of fixed aliases. Publish app names in fold order |

Run `bash check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN and RUST_TREE set. Run `bash check.sh bench` for
paired measurements of package line diagnostics. Use `bash check.sh bench-fonts`
for font frame selection and declaration equality. Measure elapsed time
per equal batch and peak process RSS, alternating order. No parity claim.

## Implemented boundary

The interface above includes planned items. The following table describes
the implemented subset. The shipping compiler still uses Rust.

| Input | K owns | Outside this group or still Rust |
|---|---|---|
| Theme | Raw profile color checks, scale lookup, expansion and column locations, indexed File sources, inline string tokens and role shadowing, parameter fallback, role lookup and canonicalization, kind mapping, pin and setMode checks including diagnostic text, lexical visits, lint tuple storage and distinct measures, leaves, ClSourceMap location and authored span selection, profile stand-ins and measure lookup | Vocab construction, declaration and lint orchestration, token and measure diagnostics, scope and plan storage |
| Bind | Scale declarations and the first column refusal across all tuples, synthetic names, failed-attempt reporting and compaction, ordered profile propagation, default-mode checks, reference sets and both profile diagnostics, CSS IDs, mixed inheritance and tuple checks, reserved and tint refusals, admitted entry and ordered override storage, motion routing, distinct measures and plan selection | Scale name mirror, registered profiles, typed values, full check and retry driver, remaining diagnostics, stack resolution, sinks |
| Packages | Package source IDs and library membership, band arithmetic, inverse, span, message rewriting, namespaces, base names, group rejection, override selection, checked ClSourceMap remapping of token, icon and conditional lines, message text and reference predicates | Parsing, typed refusal storage, merge publication, occurrence walk and resolution |
| Retained | Declared font catalogs, ordered face and file snapshots, carried attribute and view packet comparison including nested JSON defaults, offer validation, lite versus full, post-bind publication and release of local slots | Span and expression equality, typed storage, grouped reads, capture and release |
| Scan | Direct identifier lookup across lexical frames, kernel role conversion, view order, raw named-class filtering, font snapshot selection and font row deferral, word ranges, dotted names, nested color expressions, string and numeric branches, strict upgrade, original literal owners, declared name cache, sorted unique words, alias reads, canonical role names and expression binding | Scoped expansion, conditional classes, statement and attribute walks, template expansion, typed reads and diagnostics |
| Scheme | File source selection, spelling and role interning, whole-value trimming, alias closure, scope of judgment, tagged alpha selection, tuple lookup by mode, name and CSS IDs and all-tuple flag | Parse, merge and check orchestration, CSS rendering |

The production manifest has 2,003 K lines. The adapter directory has 1,632
lines. The driver and oracle code outside the adapter have 4,965 lines
including private K tests. Neither scaffolding count includes data files,
generated bindings or the negative examples in repro/. See [NOTES.md](NOTES.md)
for the scratch sizes, return codes and ownership rules.

Run from this directory in the prepared environment. Outside the lane
also set EXACT3_PIN for tool identity. The build uses the parent's
unchanged base, schema, Forma, kernel style, params and type files.
imports.txt names the staged shared services. The scanner borrows a
breadth-first forest with explicit list rows. cl_theme_document
reads a projection of the syntax File. Its input retains the original
theme entry order and a string payload for each string entry. It
omits unrelated File fields and the private expression ID. Other
expression bodies outside the supported literal and identifier forms
use an opaque nonstring marker. Never use these projected IDs as
checked identities. Cross-call retention still needs the entry owner.

A fresh target builds all tests. The sampling key covers the K file,
the selected vectors and test source, the compiler pin, the mutation
runner and the joined source and imported modules. Each recorded
refusal names the failed tests and the exact altered source hash.
Parser and type rejections count separately. Each default run
recompiles and runs a witness for every executable sampled fault and
for audit cases m1, m2 and m9. It also rechecks the invalid frame and
conflicting checked type. This negative suite must produce exactly
the requested test failures with a complete version 2 JSON report.
A new sample can be forced by naming a file after mutate.

The current pass samples scope_lookup, theme_color, role_rows and
scale_tokens. For the other 19 files, oracle/replays.json binds
the original sample and compiler to
the new joined graph and current suites. Every translated refusal
must fail again in the live challenge. No fresh draw is claimed for
those files.

Two private Rust fields require read-only access in the test overlay.
The installer replaces the scratch symlinks for the types and profile
sources with local copies and appends only the accessors. Fresh runs
restore the reference links. K consumes the frame order, declaration
kinds, type IDs and actual profile names. Original sources stay intact.

The scan uses the design_rows predicates to select family and style
attributes and decide whether to attach a snapshot. The K preview
test stages shared/row_check against the same snapshot producer. The
live preview belongs to the caller that has the checked design.
Retained snapshots use separate before and current catalogs. The
adapter lends original names, stack IDs, face ranges and the component
bytes of both paths, file lengths and optional times. Only the K
declaration mismatch bit participates in the offer decision.

The separate provider tests in oracle/providers.lsrk stage the lead's
Forma parser, source book, design and folding arenas, and Plan builder.
They check package precedence, an override probe, refusal mapping and a
two-tuple Plan write using explicit responses. These tests exercise the
published interfaces independently of the Rust caller. The provider
graph has no connection to the live check_design or the existing Plan.

cl_theme_banded takes the Rust overflow setting and returns a
u64. The low 32 bits are a valid line for a result below 2^32. Codes
2^32 and 2^32 + 1 request Rust's multiplication and addition panics.
The caller sets the flag from rustc's overflow-checks option, falling
back to the compiler's effective default when absent. The package
merge already bounds band and line before using the wrapping form.
For scheme opacity, IEEE alpha bits travel unchanged. All NaNs fail
the comparison. The result is a selected index, with no floating
point result whose NaN payload could vary by architecture.

| Command | Result |
|---|---|
| `./check.sh` | Rebuild, compare both live reference and adapted results, run all checks and write evidence.json |
| `./check.sh loans` | Exercise checked scope, retained typing, fonts, Forma probes and Plan writes in K on native and Wasm |
| `./check.sh k-only` | Verify and build the static library and ABI without reading Rust source |
| `./check.sh replay` | Compare committed vectors in native release, sanitizer, Pilot and Wasm |
| `./check.sh faults` | For each exported function invert a return bit in a private copy. Require a caller to reject it. Writes oracle/faults.json |
| `./check.sh mutate` | Validate samples or rerun changed inputs. Use mutate scheme.lsrk to force a fresh sample |
| `./check.sh generated` | Run the seeded native comparison with original Rust bodies and invalid UTF-8 checks |
| `./check.sh integrate` | Test the patched scratch crate and dependent, compare adapted vectors and require a caller failure for each skipped or replaced result |
| `./check.sh overflow` | Compare the adapter with pinned Rust in all four overflow and debug assertion configurations |
| `./check.sh bench-lookups` | Compare identifier lookup, profile admission and scale expansion in release builds |
| `./check.sh bench-fonts` | Compare font snapshots and declaration equality, including adapter conversion and peak RSS |
| `./check.sh bench` | Print optimized paired samples, Rust control and peak RSS for message rewriting |

Use separate Cargo targets for concurrent drivers. Each invocation owns
its own reconstructed lower tree. Trace names prove execution only for
the functions listed for each suite. Tests from the shared schema count
separately from the design vectors.
