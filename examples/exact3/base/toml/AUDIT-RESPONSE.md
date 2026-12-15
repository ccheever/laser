# Response to the independent TOML audit

The audit compared default-feature toml 1.2.3+spec-1.1.0. The scope here
is document reading into caller-owned events. [Coverage](coverage.csv)
tracks Exact3's external API uses, plus the published diagnostic tests.
The two complete API rows are named lookup and membership. No claim
includes general serde, mutable maps, serialization or full diagnostics.

| Finding | Change and verification |
|---|---|
| 1. Multiple conversion failures | Added the audit cases first in 8ef91c61c. The old replay failed three batches. Native comparison found 11 wrong starts, including byte 2 instead of 7 for `b=0x\na=0x`. K now marks failed numbers internally, finishes syntax and table checks, then walks sorted maps and source-order arrays depth first. Both entry points match Rust. The adapter regression also checks four starts through `toml::from_str`. |
| 2. Missing offline dependency | Committed all 783 fixture byte strings with relative names and MIT license. Removed toml-test-data and its include_dir dependencies from the oracle lock. Checked an export of the committed directory with lane variables unset. Both locked Cargo builds are offline. The fixture corpus, 128 replay edits and 500,000 native edits all run. |
| 3. Tracked evidence overwritten | The runner writes only to a fresh work directory beside the Cargo target and prints its path. Compared the tracked file's digest before and after the clean run. The reviewed result is copied separately. |
| 4. Date and key guards | Every month has days zero, one, last and last plus one. Replay includes 23 and 24 for local and offset hours, minutes 59 and 60, leap boundaries, scalar extension `a=1\na.b.c=2` and array extension `[[t.a]]\n[t]\na.b=1`. The named seeds hour-bound, offset-hour, month-length and dotted-conflict change exactly those decisions. |
| 4b. Nontermination | Each command has a deadline. A timeout fails the check and stops descendants in that invocation's own process group by PID. A focused replay of `[=abc\n` passed unchanged. Disabling the inner recovery loop or forcing its first break hit the 23-second trial deadline in both cases. Main check limits are in the README. |
| 5. Dependence on corpus coverage | Explicit vectors cover a five-quote closing run, repeated dotted paths and the escape `\e`. The replay refuses quote-run, dotted and escape. |
| 6. Mutations caught only by native fuzz | Added 2002 and 2004 leap days, a backslash before a closing quote followed by a comment, prefix-related keys and opening multiline CRLF to replay. See leap-low, esc-backslash, get-prefix and ml-crlf-trim. Also seeded ctl-del, radix-first and zero-loop. |
| 7. Native calendar and span checks | Rust supplies expected fields from Value and ranges from DeTable. The harness compares those with K words, decoded text, links and payloads in both modes, including all 1,260 Rust-tree TOML files. No date-time is reparsed from a K-selected substring. NaNs compare by class and signed zeros by bits. The adapter keeps the minus sign when reboxing negative NaN. |
| 8. Wide tables | Documented the O(k²) sibling comparisons per table and key-prefix costs in [README](README.md). The new in-place sort also has a quadratic worst case. No speedup claimed. |
| 9. Error kind | Kept the byte-start interface and partial coverage. Rust supplies the text `invalid TOML`, a zero-length range when a position exists, typed schema checks and rendering. K supplies no kind or end. |
| 10. Map order | [ADOPT](ADOPT.md) names `base_toml_sorted` for Rust order and `base_toml` for document order. Sorted links follow decoded UTF-8 keys. Both readers share the same storage and lookup. The replay follows sorted links against Rust independently of lookup. The contract checks both chains and their tails on the same input. |
| 11. Tool and test provenance | Evidence uses K_PIN or LASER_PIN, the binary digest, EXACT3_PIN, Cargo.lock digest and the actual rustc version. The README separates the 1,356 replay documents on four targets from optimized native comparisons on 1,500,972 inputs plus 1,260 real files. |
| 12. Wasm checked multiply | Reproduced the undefined `__multi3` symbol with one exported u64 multiply and recorded the command, code and output in BLOCKERS.md. A focused native replay rejects the checked-arithmetic mutation on `a=0x10000000000000000`. The reader checks the limit first and wraps only the accumulator update. |

## Mutation sample

Ran these commands on the two authored implementation files. The vendored
text and number modules remain unchanged copies of base snapshot 002.

```
kmutate reader.lsrk --root . --run 'python3 -B oracle/recheck.py' --jobs 2 --timeout 110 --out "$TMPDIR/reader.tsv"
kmutate position.lsrk --root . --run 'python3 -B oracle/recheck.py position' --jobs 2 --timeout 110 --out "$TMPDIR/position.tsv"
```

The [initial reader sample](oracle/km-reader.tsv) recorded 36 refusals
(including one inner 90-second deadline) and four survivors. The
[position sample](oracle/km-position.tsv) recorded 40 refusals. These
are samples with seed 1. Each reader survivor was repeated as a named
seed in [the main run](evidence.json) after adding its counterexample.

| Initial survivor | Counterexample | Seed |
|---|---|---|
| 284, treating hex digit ten as a decimal start | `a=+a.e` and `a=-A.1` change the reported byte | signed-digit |
| 724, strict length guard for BOM | A three-byte BOM alone | bom-only |
| 760, sorting unconditionally | Document-order links for `z=1\na=2\nb=3` | force-sort |
| 769, forwarding the wrong mode | Same test checks first, next and last before calling the sorted API | wrong-mode |

No survivor was dismissed as equivalent. The NaN mutation now changes
NaN to infinity. Changing a NaN payload alone preserves the specified
class and is outside the comparison contract.
