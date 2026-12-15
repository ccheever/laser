# Lengths in exact-layout

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Set K_PIN (or LASER_PIN)
to the full commit of the compiler on PATH. The gate records this value
and checks the selected executable's SHA-256 before and after the run.
It records the Rust toolchain with `rustc --version`. Use `./check.sh build`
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
| `AuthoredPercentage<FromStr>::Err` | `u32 LA_PERCENT_EXPONENT, LA_PERCENT_NUMBER, LA_PERCENT_PRECISION` |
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
| `SharedTextProperties<Deref>::Target` | `LaTextProperties` |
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

## Joining and calling

`SOURCES` lists production files in order after the root's core sources.
The default build follows standard Rust. For the Exact3 freestanding
configuration select `LA_LENGTHS_NO_STD=true` when joining percentage.lsrk.
The base-ten power in that configuration is separately tested against
the unmodified crate built with `--cfg exact_core_no_std`.

* Construct an empty `LaCalcTable(count: 0, compare: false)`. Lend it
  a mutable `Slice[u32]` during insertion and read-only words during layout.
  Each stored row has seven words, low word first, for binary64 pixels,
  binary64 fraction, signed coefficient and decimal exponent. Borrow the
  same words alongside the descriptor for each call. Grow the session
  buffer and retry on LA_CALC_FULL. Only count rows have been published.
* Build a prefix input with one control word followed by those seven
  words per node. Control 0 is linear and 1 is a number in the px field.
  A function uses 2 plus its shared function tag. A binary operation
  uses 5 plus its operator tag. Set the argument count in bits 8 to 31.
  The length and value insertion paths validate these inputs. The former
  reports a dimension mismatch. The latter publishes a NaN entry.
* Call `la_resolve_length(value:, basis:, table:, rows:)`. Diagnostics
  follow the shared layout-unit port. Absent bases and absent answers
  have explicit presence flags. For arbitrary N, `la_resolve_lengths`
  accepts seven words per input (tag, word, three percentage words,
  presence and raw basis) and writes two per output (presence and raw).
  Discard the temporary output on a nonzero diagnostic.
* Use `la_lengths_host_root` to service the core HostBlock requests.
  The style is unchanged on diagnostic. The other functions accept the
  exact fields they read, including the low four TRBL trim bits.
* Project the font size, optional height and detached property value into
  `LaTextHeight`. `la_text_style_properties_mut` materializes defaults.
  Install the edited value back into the tree's side table. A refused
  line-height edit does not alter the projection. Property codes 1 to 4
  designate text-transform, text-indent, tab-size and line-height.
  The Debug projection delegates presentation to the caller's formatter.

## Verification boundary

The harness links stock Rust for public probes. A scratch workspace
records calls from intact test fixtures. Repeated identical requests and
answers share one vector. Each row in `oracle/vectors.xz` contains two
little-endian u32 counts followed by input and output words. The check
regenerates these bytes before accepting the committed reference.
**NaN results compare by class.** The codec maps both signs and every
NaN payload to a canonical NaN. Every other floating result compares
bit for bit, including signed zeros. For the four signed-zero folds
the gate compares the pixel word with Rust
libm and records both libm and platform bits in the evidence. The
vendored math modules and their license come from base snapshot 005.

The seeded [parser sweep](oracle/parser.rs) calls the native K
`la_lengths_parse` byte-slice binding directly on a million generated
strings. It checks all three value words or the precise Rust refusal.
This includes strings longer than the packed fixture's 256-byte buffer.
A separate byte sweep tries every byte between two ASCII digits.
Valid UTF-8 inputs are compared with Rust. Malformed sequences must be
refused at the K boundary because Rust's `FromStr` only accepts `&str`.
A mismatch reports the seed, case and first differing input.

The other scratch workspace replaces runtime bodies in the five modules.
The adapter encodes Rust values, borrows a buffer, invokes generated K
bindings and decodes the answer. Rust retains API-shaped Vec and Arc
storage, test callbacks and formatter output. K computes the table rows,
their IDs and publication state, and the values for detached text edits.
The adapter rebuilds the Rust containers on edits. It exercises runtime
calls and does not provide Rust const evaluation. Other groups' Rust
bodies remain in these suites. The Rust checkout is read-only throughout.

A separate [bypass check](oracle/adapter/bypass.py) runs a public parse
and fraction calculation against stock Rust, the intact adapter and
two copies of the call path with one binding skipped at a time. It checks
that both skips reach their injected early return and change the answer.

The scaffolding consists of 1,139 lines of Rust probes and timing code,
540 lines of Rust adapter and observation code, 223 lines of Python
overlay and bypass code, 563 lines of K probes, private tests, replay and timing
code, and 443 lines of Python and Node drivers. These counts exclude
the lead's workspace helpers and generated bindings. None counts toward
ported source.

The default gate checks 91 targeted mutations. To repeat the additional
exploratory sweep, set TMPDIR to a scratch directory and run from here
with the lane's kmutate tool on PATH. Each trial tests an isolated copy
against the committed vectors and private cases.

```sh
cd ..
for f in calculation percentage positioned resolve style_forms
do
    kmutate "lengths/$f.lsrk" --seed 3 --root . \
        --run 'cd lengths && python3 -B oracle/fault.py' --out "$TMPDIR/$f.tsv"
done
```

[Trial results](oracle/kmutate.tsv) and [survivor analysis](mutation-survivors.tsv)
cover the five local implementation files. The vendor files are unchanged.

## Result

All five source rows reached rung 3. See [coverage.csv](coverage.csv)
for the source mapping and [evidence.json](evidence.json) for target
checks, vector counts, mutation witnesses and suite totals. The timing
baseline and unresolved costs are in [research.md](research.md).
See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the independent findings and rerun.
