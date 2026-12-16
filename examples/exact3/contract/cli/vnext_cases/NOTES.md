# Joining vNext cases

The pinned reference has 30 test functions and 4,143 lines across the six
files. The GROUPS.tsv total is six lines larger, one per final newline.
The group ledger uses the physical line counts in the brief.

## For the lead

No schema changes requested. The integration branch supplied the
compile_call and diagnostics shared operations. oracle/reports.py stages
the shared schema as a sibling, joins those operations in a test module
and keeps arena-taking functions private at the Wasm boundary.

The driver and edits directories have no implementations in the checkout
used for this run. We still need cli_compile, cli_compile_warned,
cli_compile_path, cli_compile_path_source_all, cli_check_path,
cli_check_path_source and cli_check_and_fix_path. Warned text has no
matching kind in cli_compile_begin. Kind 5 reads a path. Keep warned
text on the warning batch path until the driver provides that operation.
The local single-file repair pass can retire when edits supplies the
producer and transaction. Also join the scenario why and preview views,
gallery verification, compiler session overlays, runner and syntax CST
events before claiming replay of entire cases.

The syntax group's cs_cst_query already handles public CST children.
The 259 captures now exercise reconstruction, counts, delimiter balance
and node lookup at the midpoint. Reuse the parser's emitted events when
joining the syntax producer. No second tree schema is needed.

The scanner adapter replaces the body in contract-syntax for this
experiment only. The syntax owner retains its coverage. Combine through
the syntax owner's adapter when both groups are linked, so the scanner
is linked once. The scanner adapter now uses cli_vnext_page to avoid
multiplying the source size by five before creating a u32-length loan.
The caller must keep the same immutable snapshot across retries. Scratch
outputs are under `$CARGO_TARGET_DIR/vnext-audit/full`.

## Failure set at the pin

The original and scanner-backed tests both returned 101 for vNext.

| Test | Original failure output |
|---|---|
| llp1223_001::llp1223_first_class_typed_ast | runner boot at llp1223_001.rs:31, `unrepresented style alternative for style.transition` |
| llp1223_001::llp1223_zero_silent_drop_styles_and_media | runner boot at llp1223_001.rs:31, `unrepresented style alternative for style.transition` |
| llp1223_003::llp1223_real_app_vnext_dogfooding | llp1223_003.rs:765, `apps/shop/app.contract drifted from contract fmt --canonical` |
| style_chrome_a11y_api_query | main.rs:38, `implement missing format-7 constructs: {"regions.style-binding.computed": 1}` |

The mismatch prints the full shop source twice. See stock-vnext.log and
joined-vnext.log under the check's scratch directory for the raw output.
No failing assertion is removed. Supplemental observations after a stock
panic are separate from the original tests. The runner assertions after
failed boots remain unreachable.
