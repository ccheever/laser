# Contract authoring diagnostics

This group owns the parent warning pass and the element lint pass. The
[lowering plan](../PLAN.md) fixes the common storage and join. This is the
interface map. See [coverage.csv](coverage.csv) for implemented scope.

| Rust item | K operation | State and publication |
|---|---|---|
| warnings::MAX_WARNINGS | CL_MAX_WARNINGS | Immutable limit on the ranked prefix |
| warnings::warnings | cl_warnings | Start with empty styles and no prior rows |
| warnings::with_text_styles | cl_warnings_with_text_styles | Job owns traversal, source keys, navigation ancestry, delayed platform rows, clock sets, colour uses and final stable selection |
| warnings::refusals_view | cl_warnings_refusals_view | Schedule the content group's independent names pass even when warnings are off |
| warnings::horizontal_flex | cl_warnings_horizontal_flex | Re-export from warnings_layout |
| warnings::TextStyle, TextStyles | ClTextStyle, ClTextStyles | Re-export from warnings_content. Entry lends one lowered style generation |
| warnings::line_height | cl_warnings_line_height | Visitor and threshold belong to warnings_layout |
| lint::lint, lint::lint_with_views | cl_lint, cl_lint_with_views | Lint job owns component schedule, substitutions, ordered errors and truncation. Optional package views belong to the caller |
| lint::lint_unused, lint::lint_unused_with_views | cl_lint_unused, cl_lint_unused_with_views | Same job computes root reachability and non-SVG literal eligibility before filtering the capped result |
| lint::unknown_tag | cl_lint_unknown_tag | K chooses vocabulary or SVG repair before spelling |
| lint::fragmentation, lint::react_native, lint::css_hint | cl_lint_fragmentation, cl_lint_react_native, cl_lint_css_hint | K owns repair vocabulary and logical side mapping |
| lint::active_migration_hint | cl_lint_active_migration_hint | K selects property and migration suffix |
| lint::inset_conflict | cl_lint_inset_conflict | First authored conflicting pair and logical span |
| lint::unknown_attr, lint::attr_refusal | cl_lint_unknown_attr, cl_lint_attr_refusal | K chooses repair, handles CSS declarations and constructs message bytes |

The producer lends immutable syntax, checked types, declaration and service
rows for one synchronous generation. Keep spans and occurrence ordinals
separate. K owns temporary indices, output order and diagnostic construction.
Only publish the returned prefix after success. Discard scratch on refusal,
retry capacity with fresh storage and discard unpublished work on a trap.
The caller owns the published list independently of plan success. No
borrow survives return. Service rows supplied by other groups are credited
to their producers. The Rust oracle and integration adapter earn no coverage.

Run `./check.sh` with the compiler and cache environment from PORTING.md
and RUST_TREE pointing at the pinned workspace. Use `./check.sh bench` for
a paired baseline of repair generation on the same authored names and
values. Compare complete results, alternate measurement order and keep
raw times and process peak memory. Timing alone cannot establish parity.
