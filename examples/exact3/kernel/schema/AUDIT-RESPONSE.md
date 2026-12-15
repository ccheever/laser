# Response to the independent schema audit

The audit refuted the original claim. The negative-zero result was wrong, and some tests never reached the functions they were meant to cover. The corrections below apply to Exact3 fa6a2bcc with Rust 1.100.1 and Laser dc92ac9. The coordinator owns the independent verdict.

## Findings and checks

| Finding | Change | Reproduction or evidence |
|---|---|---|
| F1. Unused text implementation | The Rust oracle now constructs offers, fonts, controls, button sets, styles, paragraphs, runs, edges and metrics. K replay reads the results, including optional fields, borrowed text and float bits. | In oracle/audit.rs and oracle/replay.lsrk see offer, validity, buttons, style and markup. The 17 previously unused text functions ran in the trace below. Mutations m0–m4 now change answers. |
| F2. Negative-zero height and baseline | First recorded the default paragraph, width 5, height −0 and present baseline −0 in 77bf7c60. Rust returned positive zero for both. Then changed sc_nonnegative to retain only strictly positive values in 0293d0d6. | Before the fix, test_sc_vector_688 failed in all three arms, 134/135. After the fix, 135/135. The trim_edge vectors check bits and the gate reverses the comparison in mutation 58. This follows the pinned result for a signed-zero tie. |
| F3. Missing K data and generator | Committed rom.lsrk. The K reader indexes schema.json. K validates the schema, constructs the digest input, computes SHA-256 and emits both constants including byte escaping and decimal formatting. The host transports files and allocates ABI buffers. | Run ./check.sh k-only with RUST_TREE unset. The full check also runs this with the reference and lane variables removed, then regenerates and compares the entire module. The indexed image is 270,453 bytes and the digest is 0x53d84c4c883593c1. The reader tests include test_sc_source. |
| F4. Hard-coded paths and Darwin-only measurement | Scripts use the crate directory and exported tools, tree and caches. The benchmark uses posix_spawn and wait4 for each child, converting Linux KiB to bytes. The clang driver disables contraction on both hosts. | Ran k-only and bench from an archive in a directory containing a space on macOS, then ran the full gate in a fresh archive. No local Linux run. See README.md for variables. |
| F5. Other unexecuted functions and branches | Added time and host labels, all snap alignments, soft hyphens, axes, metric numbers and roles, codec variant names and byte bounds. Also exercised symbol operations 5, 6, 7, 10 and 11 and clearing style bits. | See labels, along, shown, axes, number, role_of, descriptor, test_sc_buffers, symbol_fields and clear. The 43 descriptor vectors compare the variant field. The other descriptor fields have weaker evidence. |
| F6. Failure branches and boundaries | Added malformed and crossing tree ends, invalid node 38, short title buffers, six-digit CSS escapes and a duplicate packed ID. Factored out the live span guard and slot insertion so tests can observe each guard independently of other validation and the fixed valid table. | test_sc_invalid_tree checks the predicate and public status 2. test_sc_duplicate_id checks refusal and unchanged prior state. test_sc_short_alert checks short, malformed and exact-fit input. See node_edge and font_features for Rust answers. |
| F7. Short output treated as absent | sc_copy, sc_byte and sc_output now distinguish SC_SHORT from SC_NONE. The adapter starts with eight bytes and retries symbol output on SC_SHORT. | test_sc_short_symbol failed before the change, 203/204. It now distinguishes missing, three bytes for a four-byte value, and an exact fit. test_sc_buffers covers propagation. Mutation 59 restores the ambiguous result. The integrated symbol tests exercise resizing. |
| F8. No direct hash evidence | Recorded byte writes and u64, u32 and usize updates including overflowing products. Compared state after the bytes, the wide word and the final updates. | Five hash predicates run in all three arms and on Wasm. Mutation 35 changes the wrapping multiplier. The exact checked multiplication edit is a separate overflow probe in oracle/mutate.py. |

## Audit mutations

The first 30 existing seeds remain. For m0 through m27 the corresponding zero-based seed is 30 plus the audit number, with the m5 distinction below. A seed passes the gate only when its focused predicate returns false in Pilot, optimized native and forced-check sanitizer native. A compiler error, unrelated failure or trap cannot count as an ordinary refusal.

| Audit edit | Check that distinguishes it |
|---|---|
| m0, m1, m2, m3, m4 | validity at zero, scaled line height, fourth font presence, mini selection, one nonfinite trim edge |
| m5 | Changing the multiplier gives an ordinary false result. Replacing wrapping multiplication with checked multiplication separately requires Pilot overflow and status 2 on both native arms. |
| m6, m7, m8 | soft hyphen replacement bytes, both snap axes, the eighth retained axis |
| m9 | number_in refuses em and rem even on the release-only cross-kind inputs. The initial iOS and Mac filter missed these. The recorder now examines all six columns. |
| m10, m11, m12 | first two time formats, invalid span end, first invalid node |
| m13, m14 | Apple asset bytes, insufficient title capacity |
| m15, m16, m17 | scroll edge masks, paint rank, exactly 100 percent |
| m18, m19, m20 | sixth hex digit, symbol role distinct from row, duplicate slot |
| m21, m22, m23, m24, m25, m26 | glass policy, even-odd path prefix, sf prefix, named metric prefix, no- keyword, alert message assertion |
| m27 | clearing a previously set bit |

Seeds 58–66 also check signed zero, short output, codec variants, unequal offer axes, markup case, role indexing, default object sizes, authored boxes and text weight fallback. Mutants run their affected group or private test. The unmutated build runs all comparisons and both integration suites.

## Reachability and limits

As a separate measurement, I added entry counters to a scratch copy of the generated native C, compiled it with contraction disabled and called the same 243 schema tests. All returned true. The counts below are calls, including nested calls. The gate itself uses the original compiler output.

| Functions in order, omitting sc_ | Calls in the same order |
|---|---|
| markup, definite, max_content, offer_valid | 6, 7, 7, 14 |
| font_valid, controls_valid, buttons_valid, button_get, button_font | 84, 28, 28, 56, 28 |
| initial, scaled, paragraph, inline_empty, scaled_edges | 16, 15, 1, 35, 20 |
| run, run_ref, metrics_valid | 15, 15, 35 |
| time_format, control_host, shown, along, from_axes | 12, 9, 19, 32, 7 |
| number_in, role_of, descriptor, at | 438, 6, 43, 2 |

coverage.csv keeps 7 files at rung 1, 15 at rung 2 and 2 at rung 3. The assignment's 5,876 lines include one extra line per file compared with 5,852 newline characters. The build is specialized to this pin. Regenerating the digest requires the original codec sources. Building the library uses committed K alone.

The adapter takes enum declarations and one metric constant from Rust and translates returned prefixes and spans. Only confirmation and font_features have whole-file integration claims. Of the other files, the suites exercise the hasher, overflow, scrolling, selected name and wire lookups, mask operations, length and text size, variation parsing and formatting, icon parsing and symbol paths. Extra native comparisons have no Wasm arm. Node runs the exported schema tests and excludes the three base tests. The gate requires exactly 12 schema passes with no skips and 37 scene passes with the existing single ignored cost test. No rung 4 is claimed.
