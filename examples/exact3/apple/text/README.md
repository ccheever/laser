# Apple styled text

Run `./check.sh` with the port environment and RUST_TREE set to the pinned
Exact3 checkout. Run `./check.sh build` for the lead's archive and
`./check.sh mutate` for source mutations. The scope is the five paths in
coverage.csv. Shipping Rust stays in place.

## Interface and lifetime contract

Targets include planned operations. Only coverage.csv and evidence.json
describe exercised work. The lead owns the shared types in ../types.lsrk.

| Rust surface | K target | State and publication |
| --- | --- | --- |
| StyledMeasure, PlatformStyledMeasure, StyledPlatform::measure | apple_measure, apple_text_offer, apple_text_span | A call owns the run and paragraph rows, ordered UTF-8 slab and operation 401. The foreign callback borrows them synchronously and edits the initially NaN answer. |
| Session::boot_styled, boot_styled_inputs, boot_styled_selected | apple_text_boot_styled, apple_boot_styled_inputs, apple_text_boot_styled_selected | The session consumes one measurer and registry. Only the engine owner publishes a prepared engine. |
| create_styled, styled_input_constructors!, exact_session_create_styled | apple_text_create_styled, apple_session_create_styled | The ABI consumes links even for an empty plan. The caller owns the resulting session or failed handle. |
| mac_text::for_plan, cached, Labels::measure | apple_text_for_plan, apple_text_label, apple_text_store, apple_shared_label_find and insert | Each window owns 128 buckets with eight answers each. Compare complete keys. Hits do not refresh order. Release on window drop. |
| SharedCoreTextShaper, install | apple_text_install | Session and driver share the shaper. The host retains CTFont objects and handles platform effects. |
| appkit::DrawFonts, Clone, Default, project, get | AppleFont, apple_tier2_text_project, apple_tier2_text_get | A frame retains the catalogue and lends font pointers through frame release. |
| exact_session_font_ref, exact_session_tier2_invalidate_env | apple_session_font_ref, apple_session_tier2_invalidate_env | The session lends the font, resets caches and advances its wrapping revision. |
| exact_session_tier2_benchmark, exact_tier2_benchmark_into | apple_session_tier2_benchmark, apple_tier2_benchmark_into | The session owns JSON until replacement. The second form borrows caller capacity. |
| exact_session_stress_prepare, exact_session_stress_reflow | apple_session_stress_prepare, apple_session_stress_reflow, apple_text_budget, apple_text_visible | A window releases the prior corpus before preparation. Reflow replaces the wire loan. |

The inherited scalar harness extracts Rust expressions and projects the
paragraph conditions onto flags. The adapter is disposable. See research.md
for limitations. The initial oracle and adapter have 80 and 43 lines.
