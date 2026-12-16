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

## Second pass, 2026-12-15

A later session reviewed the work above, kept it, and continued the
STEER items. It ran under compiler 335a4d45 (Update 6) after merging
origin/port/exact3 twice. The table lists what changed and what checks it.

| Item | Change | Check |
| --- | --- | --- |
| Stale vendored copy (R13) | vendor/style_api/json.lsrk was an older copy of engine/style/api. It is now byte-equal to the live file. The unused style.lsrk copy was removed. The refreshed reader has no depth cap and marks a lone surrogate with byte 255. es_parse now applies serde_json Value's rules itself: finite numbers, no lone surrogate and at most 127 nested containers. | test_es_number_* add depth 125 to 127 arrays and objects (126 and 127 levels pass, the 128th container is refused, matching Rust), lone and paired surrogates in values and keys, 9e999, 0.5e400 and -0.1e309. The session-start K passes the same 259 tests, so the refresh preserved results. |
| Vendored base snapshot (R13) | run.py prints, for each vendored base and TOML file, every published snapshot it equals. It fails when a file equals none or is not the newest snapshot that publishes it. evidence.json records the snapshot per file. | Every file equals snapshot 006, its newest publication. |
| Value rules as mutations | Directed edits for the container test, the depth bound, the surrogate byte, the exact token loan and numbers led by 9. | mutations.txt has 122 edits. Each must fail native replay and development Wasm. |
| kmutate sweep (STEER 2) | `kmutate FILE.lsrk --root . --run 'python3 oracle/mutate.py --wasm' --seed 2 --max 60` ran once on each of the seven implementation files, and again on table.lsrk after each change. Reports are in [oracle/km/second-audit](oracle/km/second-audit). | 21 survivors in the first sweep of 420 edits, and 2 in the second. New tests: test_es_table_guards, test_es_node_digits, test_es_program_error_absent, test_es_trace_css_default and test_es_parse_exact_loan. New vectors cover the competing missing-field messages, u32 bounds and the depth and number cases above. Equivalent survivors are listed in [mutation-survivors.tsv](mutation-survivors.tsv) with their reasons. The last table.lsrk sweep refused 60 of 60. |
| R11 generated inputs | The generator draws from 32 atoms, including out-of-range numbers, surrogates, 30-digit integers and nesting depths of 125 to 130. Refusal texts get invalid bytes. | 1,700,000 installs and property comparisons. At least 1,059,139 each for mixed chains, program errors, row tokens and omissions, and 1,112,064 range Debug texts. No differences. |
| Compiler 335a4d45 | The whole check was rerun and evidence.json regenerated. | See [evidence](evidence.json). |

The macOS 27 host needs Apple clang and Xcode's linker for the ASan
arm. See README.md and research.md.
