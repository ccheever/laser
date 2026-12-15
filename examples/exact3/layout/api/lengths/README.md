# Lengths in exact-layout

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Use `./check.sh build`
for K alone and `./check.sh bench` for the paired workload.

## Ownership contract

| State | Writer and lifetime |
|---|---|
| Percentages and intermediate products | K parses borrowed UTF-8 bytes and returns a three-word value or a diagnostic. Wide arithmetic temporaries die on return. |
| CalcValue | K checks dimensions and the 64-node limit before publishing a prefix program. The builder owns the temporary words. |
| CalcTable | The session lends word storage. K appends whole programs, decides when to fold and marks the evaluator selected. Failure leaves the previous prefix readable. Tree freezes the published table for layout. |
| Geometry and alignment | K borrows the style projection, bases and frozen table. One result carries the first diagnostic or all the resolved axes. HostBlock owns publication after its last reply. |
| Text | Tree owns immutable property slots. K works on detached values and publishes a new line height and property value together on success. A property ID is meaningful only in its owning tree. |
| Test boundary | Rust supplies the original test fixtures, borrows input buffers and transports K results into the Rust API. No loan escapes the call. |

## Interface index

The split follows the lead's index. Each group-specific projection reads only
the fields named by its Rust operation.
### src/percentage.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `AuthoredPercentage` | `LaAuthoredPercentage` |
| `AuthoredPercentage<FromStr>::Err` | `LaAuthoredPercentageErr` |
| `AuthoredPercentage<FromStr>::from_str` | `la_authored_percentage_from_str` |
| `AuthoredPercentage::from_basis_points` | `la_authored_percentage_from_basis_points` |
| `AuthoredPercentage::fraction` | `la_authored_percentage_fraction` |
| `AuthoredPercentage::is_zero` | `la_authored_percentage_is_zero` |
| `AuthoredPercentage::checked_add` | `la_authored_percentage_checked_add` |
| `AuthoredPercentage::negated` | `la_authored_percentage_negated` |
| `AuthoredPercentage::sum_against` | `la_authored_percentage_sum_against` |

### src/calculation.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `CalcValue { Linear, Number, Compare }` | `LaCalcValue.Linear / .Number / .Compare` |
| `CalcValue<From CalcExpression>::from` | `la_calc_value_from_calc_expression` |
| `CalcFunction { Min, Max, Clamp }` | `u32 LA_CALC_FUNCTION_…` |
| `CalcOperator { Add, Subtract, Multiply, Divide }` | `u32 LA_CALC_OPERATOR_…` |
| `CalcComparison` | `LaCalcComparison` |
| `CalcValue::compare` | `la_calc_value_compare` |
| `CalcValue::binary` | `la_calc_value_binary` |
| `CalcValue::reads_basis` | `la_calc_value_reads_basis` |
| `CalcTable::insert_length` | `la_calc_table_insert_length` |
| `CalcTable::insert_value` | `la_calc_table_insert_value` |
| `CalcTable::upper_bound` | `la_calc_table_upper_bound` |

### src/style/resolve.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `resolve_stretch` | `la_resolve_stretch` |
| `resolve_length` | `la_resolve_length` |
| `resolve_lengths` | `la_resolve_lengths` |
| `resolve_nonneg_edges` | `la_resolve_nonneg_edges` |
| `resolve_margins` | `la_resolve_margins` |
| `resolve_signed_edges` | `la_resolve_signed_edges` |

### src/style_forms.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `SizeKeyword { MinContent, MaxContent, FitContent, Stretch, Content }` | `u32 LA_SIZE_KEYWORD_…` |
| `SizeKeyword::name` | `la_size_keyword_name` |
| `SizeKeyword::is_intrinsic` | `la_size_keyword_is_intrinsic` |
| `SizeKeyword::evaluate` | `la_size_keyword_evaluate` |
| `TextIndent { amount, hanging, each_line }` | `LaTextIndent` |
| `TextIndent<Default>::default` | `la_text_indent_default` |
| `TabSize { Spaces, Length }` | `LaTabSize with LA_TAB_SIZE_…` |
| `TabSize<Default>::default` | `la_tab_size_default` |
| `TextCase { None, Uppercase, Lowercase, Capitalize, MathAuto }` | `u32 LA_TEXT_CASE_…` |
| `TextTransform { case, full_width, full_size_kana }` | `LaTextTransform` |
| `TextProperties { indent, tab_size, transform, line_height_number }` | `LaTextProperties` |
| `SharedTextProperties` | `LaSharedTextProperties` |
| `SharedTextProperties<From TextProperties>::from` | `la_shared_text_properties_from_text_properties` |
| `SharedTextProperties<Deref>::Target` | `LaSharedTextPropertiesTarget` |
| `SharedTextProperties<Deref>::deref` | `la_shared_text_properties_deref` |
| `SharedTextProperties<Debug>::fmt` | `la_shared_text_properties_debug_fmt` |
| `SharedTextProperties<PartialEq>::eq` | `la_shared_text_properties_partial_eq` |
| `SharedTextProperties::unsupported` | `la_shared_text_properties_unsupported` |
| `SharedTextProperties::unsupported_measurement` | `la_shared_text_properties_unsupported_measurement` |
| `TextProperties::resolve_indent` | `la_text_properties_resolve_indent` |
| `LineHeightValue { Normal, Number, Length }` | `LaLineHeightValue with LA_LINE_HEIGHT_VALUE_…` |
| `TextStyle::properties_mut` | `la_text_style_properties_mut` |
| `TextStyle::set_line_height` | `la_text_style_set_line_height` |
| `TextStyle::used_line_height` | `la_text_style_used_line_height` |
| `TextStyle::font_size_unit` | `la_text_style_font_size_unit` |

### src/positioned.rs · lengths

| Rust item and public members | K interface |
|---|---|
| `relative_offset` | `la_relative_offset` |
| `abspos_self_alignment` | `la_abspos_self_alignment` |
