# Sources group response to both independent audits

The rerun uses compiler 91ed8193 and Exact3 fa6a2bcc. The finding numbers
below identify the later review first and the earlier review second.
[Evidence](evidence.json) records the commands, counts and binary hash.
[Research](research.md) preserves failed runs and known limits.

## F1 and finding 1 · Unicode escape rejection

The old join mixed the lead's 006 radix reader and the group's older JSON
readers. The seven malformed substitutions in [modules.rs](oracle/modules.rs)
cover the owner value, escaped owner key, image scheme, null scalar, and
three places where an invalid escape could cause a rewrite. Each used
case failed in isolation against the saved stale join on native, sanitizer
and Pilot. The same focused run passed 14/14 after the refresh, including
seven other checks. Valid escapes and absent versus empty strings are
also covered.

All four private base files now match 006. Every check compares their
bytes and the five base files joined from the lead against the published
snapshots, prints the matches and requires the newest version. In scratch
the check refused a 005 JSON reader and a privately edited copy. The native
generator includes invalid plus escapes, surrogates, key extensions,
duplicate members, malformed numbers and truncation. It compares both K
entry points with serde_json on a million generated substitutes.

## F2 and finding 2 · Ascending keys

The 006 key tape uses merge sort. The native comparison tests both key
orders, checks owner and scheme, and compares the entire canonical edit
with Rust. The table shows minimum wall times in microseconds across three
attempts from the Linux archive run.

| Numbered keys | Order | Rust rewrite | K lookup | K rewrite |
| ---: | --- | ---: | ---: | ---: |
| 1,000 | ascending | 249 | 346 | 574 |
| 2,000 | ascending | 526 | 702 | 1,173 |
| 4,000 | ascending | 1,138 | 1,410 | 2,340 |
| 8,000 | ascending | 2,365 | 2,625 | 4,512 |
| 16,000 | ascending | 4,516 | 5,324 | 8,879 |
| 1,000 | descending | 185 | 1,775 | 3,340 |
| 2,000 | descending | 379 | 3,800 | 7,208 |
| 4,000 | descending | 791 | 8,144 | 15,416 |
| 8,000 | descending | 1,132 | 15,110 | 26,668 |
| 16,000 | descending | 3,212 | 36,666 | 70,907 |

The check enforces snapshot identity and exact results. Timings on this
shared host vary. Descending keys remain slower. Separately, inserting
sorted module declarations and comparing package conflicts can still take
quadratic time in the number of declarations.

## F3 and finding 3 · Returning Rust answers after calling K

The [integration runner](oracle/adapter/run.py) requires a positive call
for each of 34 host entries, including the new options shape name builder.
It then bypasses each entry separately. It requires the bypass to fire,
the recorded binary to exit with Rust test failure and a named test to
fail. A passing test run rejects the adapter. The test binary runs all its
cases because the first caller can legitimately expect a default value.

The [extra targets](oracle/probe.rs) exercise duplicate first positions,
state precedence, option parameters, a used effect, an empty versus absent
scheme, a gated sequence, a helper returning a GraphQL literal, an invalid
method, and a state-dependent launch. They run against the original Rust
and the replacement. Both unchanged Cargo suites run before these probes.

In scratch I repeated both root-name faults against the supplemental target.
One called K on the real arguments and the other used empty inputs. Both
then returned the original Rust maps. Both passed the positive tests and
both were rejected at the first bypass with
`cl_root_names_first bypass did not fail a test: 0`.

## F4 and finding 5 · Surviving mutations

| Review mutation | New check |
| --- | --- |
| X4 | Longer and escaped extensions of owner, images, scheme and effect. The mutated lookup fails test 200. |
| X7 | Eight helper expansions succeed and nine reach the limit. The earlier cutoff fails test 120. |
| X8 and M11 | A three-word stack exhausts after marking derive body zero. Reusing the same seen buffer with six words must find the forbidden child. The mutation fails test_cl_sources_retry_seen. |
| X9 and M12 | A truncated percent-encoded UTF-8 pair collides with one replacement character. The mutation fails test 470. The native check also compares every encoded byte pair. |
| M8 | The unchanged base_json rechecks the short tape. Its error maps to the same CL_NONE. See [equivalence notes](mutation-survivors.tsv). |

I replayed both lists in scratch against the checked Pilot interpreter.
Of the 21 review entries, including the two shared mutations, 20 failed
a test. Only M8 passed. I matched the expressions for X3 and X6 because
their reported line numbers differed from the checkout.

[Seeds](oracle/seeds.tsv) now include the four non-equivalent survivors.
The fresh kmutate sample also exposed three missing branches in the
module table checks. The new cases reject all three. Full checkouts with
kmutate rerun 40 faults per implementation file and compare the results
to the archived sample, excluding elapsed time. The five equivalent
changes in the new sample have individual reasons. The ledger also keeps
M8 and one equivalent change from the previous sample.

## Earlier finding 4 · macOS linking

The launcher and mutation builder disable Cargo release LTO before
linking Cargo artifacts with standalone rustc drivers. The check still
discovers those artifacts through Cargo JSON. This uses the setting the
reviewer verified on macOS arm64. I reran on Linux x86-64 only.

## Earlier finding 6 · Short output

The module adapter now checks CL_NONE before slicing. It reserves storage
for the inserted member in the temporary string and tape, and doubles
the output capacity on a short write within the u32 ABI. A K test supplies
a one-byte destination. The compiled_effect probe uses 500 numbers that
expand on serialization and checks the full rewritten string after retry.

## Scope and reproducibility

The eight assigned Rust paths each have one coverage row. The options
shape name is built in K. The type checker supplies checked types, type
display and Debug spellings. The surrounding lowerer supplies scope,
expression, extension, origin and Plan operations. The adapter has no
serde decoder. The K-only check builds native and Wasm with RUST_TREE
unset. The main check writes its results under CARGO_TARGET_DIR. See
[README](README.md) for staging and [REPORT](REPORT.md) for the run totals.
