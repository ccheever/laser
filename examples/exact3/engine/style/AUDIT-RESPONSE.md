# Style audit response

The first replay with the new vectors failed 30 of 216 cases. Both
native builds and Pilot disagreed with the pinned Rust answers. These
tests preceded the implementation changes. The rows in [coverage.csv](coverage.csv)
claim only the exercised portions of the bridge. All four production
files remain partial.

| Finding | Change | Regression check |
| --- | --- | --- |
| S1, overflowing JSON and a panic during selection | es_parse checks every numeric token with snapshot 006 base_read_number before publishing a tape. JSON projection no longer unwraps a parse result. | test_es_number includes 1e9999, 1e309 and -1e400 inside rows and unused fields, and finite and underflow controls. The linked generator reads the table and projects accepted rows. |
| S2, repeated omission key | Validate only the surviving refusal for an identical key. Select the earliest immediate error by decoded lexical key. Retain the lexical tie break for different spellings of one integer. | test_es_competing_0, 5 and 6, the alias cases and test_es_shadowed_unrelated. Generated tables put a malformed refusal before a replacement. |
| S3, error precedence | Map diagnostics visit present fields in lexical order, including the first unknown reader key. Missing fields and sequence elements follow declaration order. The same rule applies inside ranges. | test_es_competing_1 through 8, range_failure_through_table and the mixed_chains generator compare exact messages and visit charges. |
| S3 and A3, error formatting | Decode number kind and bits before formatting. Use base_display in JSON mode and the kernel style Debug escape table. | test_es_competing_9 through 15 cover u64 overflow, backspace, -0, 0e0 and other exponents and controls. Regenerate the table with rustc and compare a range refusal for every Unicode scalar. |
| S4, program errors | es_program_error locates the first invalid byte or reports the type of the non-array container. | test_es_program_error and the generated program_errors comparison include negative, oversized and non-integer bytes, strings and null. |
| S5 and A1, catalogue and length | Compare the complete v1 bytes including digest with an independently hashed reference. Use digest-valid lengths of 71, 72 and 75. | test_es_install_39, 40 and 43 name the lengths before SHA. Directed faults change the header byte, lower the minimum and reject equality at the payload boundary. |
| S6, skipped bindings | Require both error wrappers and every other observed entry. Save the executable that completed each call. Rerun it with one binding returning early and require both the skip marker and a failing exit. | refusal_through_selection, range_failure_through_table, the original suite, mounted traces and linked vectors. The evidence lists completed and skipped names separately. |

## Reproduction

Run the [full check](check.sh) as documented in [README.md](README.md).
It compares the vendored base files with snapshot 006, verifies fresh
Rust vectors, and tests directed faults on native and Wasm. The Wasm
gate requires successful compilation with the full test inventory and
an observed failing test. The separate discovery command is

~~~sh
kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm'
~~~

Run it once per top-level implementation file. Each copy assembles its
own [ordered sources](order), [private tests](oracle/replay.lsrk) and
[committed vectors](oracle/vectors.lsrk). See the [sample logs](oracle/km/fixes),
[directed edits](oracle/mutations.txt), [equivalences](mutation-survivors.tsv)
and [evidence](evidence.json). The integration build uses the pinned Rust
tree. The independent K build needs only the checkout and the tools.
