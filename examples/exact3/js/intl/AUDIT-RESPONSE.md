# Response to the independent JS Intl audit

## Second review on compiler update 4

The second review of `3b5476346` reopened the provider and catalogue.
Commit `8e36b1207` lowered both rows. Commit `30cc6dd1f` added the
[public calls](oracle/domain.rs) before the implementation changed.
Against the original K on compiler `9d7587d8`, 122 date results, 52 number
results and two provider lookups differed from Rust. Those 176 differing
lines included all eleven findings. Commit `9dc358919` contains the
implementation and expanded checks. Shared base files matched snapshot
006 byte for byte after refresh.

### Formatting and validation

The default check runs the same example against the reference crate and
the K-backed consumer. It compares complete output lines, including
validation, error text, invisible marks and spacing, on both data sets.

| Finding | Change in K | Regression checks |
|---|---|---|
| F1 | `intl_period_name` reads the hour transitions from the first flexible label, counts through the requested hour and wraps before the first transition. | Each hour in Taiwan, Hong Kong, Traditional Chinese and ROC calendar cases, plus Chinese and 24-hour controls. `test_intl_dates_flexible` checks wraparound and buffer exhaustion. |
| F2 | `intl_gmt` emits a localized seconds field for non-minute offsets, retaining zero minutes when necessary. | Montevideo and Monrovia, plus direct checks for 3,601 seconds and 119 seconds and a short destination. |
| F3 | `intl_metazone` retains the active period's offset pair. `intl_zone_variant` declines a specific name if neither offset matches the actual wall offset. | Historical Berlin, New York, Athens, Regina and Whitehorse, including whole hours where the name would be wrong. |
| F4 | `intl_build` requests CurrencyEssentials for the selected numbering system before trying the empty attribute. | Negative USD with code, symbol and narrow symbol, in all three notations, with Arabic, default and Latin digits. |
| F5 | `intl_significand` keeps the selected pattern when a carry reaches another power using the same divisor. Plural selection uses the rounded significand. | Arabic compact 9999, 9999.999 and 10000, plus 99.5 percent. `test_intl_compact_promotion` separates the pattern's power and divisor. |
| F6 | `intl_subregion` parses one subdivision subtag. An explicit region takes precedence over `sd`. A valid `rg` overrides either for region-priority calendar selection. The cache retains the canonical key. | All reported `rg` and `sd` calls, including successful and refused formatter construction on pruned data. Tests include numeric regions, conflicting keys and invalid lengths. |
| F7 | `intl_fixed_key` follows fixed-width ZeroMap search. `intl_parent` follows VarZeroVec search, which removes the midpoint after each unsuccessful comparison. Absent optional parent fields must be zero filled. | Parents byte 38 bit 0 and likely-subtags byte 281 bit 7, all other single-bit flips, and each prefix of each table. The check compares response locale and bytes or error kind, including a marker without a root entry. |
| F8 | Compact promotion requires a carry into the next divisor exponent. An input already at that magnitude retains its original pattern. | Spanish compact 999999999 versus 1000000000, the trillion boundary and 99999999 percent. |
| F9 | The name variant comes from the provider's standard and daylight offsets at its quarter-hour timestamp. The zone transition still supplies the actual local clock. | Fort Wayne, Madeira, Portugal and Boise. `test_intl_dates_variants` exercises special timestamps, signed eighth-hour encodings and daylight offsets. |
| F10 | The same numbering-system lookup as F4 selects Persian currency spacing with Latin digits. | USD 12.5 and compact CHF 958, with and without the Latin override. |
| F11 | Negative years with the Hebrew numeric override use its 19-digit decimal width. Date-only patterns use the plain decimal fallback. A clock loads localized signs and digits. | Both reported negative dates and English controls, plus a combined date and time from the expanded generator. `test_intl_dates_padded_year` checks every short destination. |

### Mutations accepted during review

All three changes are in [the targeted mutation list](oracle/mutations.tsv).
`test_intl_cache_payload_end` counts the marker entries while skipping a
payload ID at the count boundary (B). `test_intl_dates_cycle_end` checks
29 February and 1 March 2000 (G). `test_intl_case_signed_delta` exercises
a synthetic negative case delta at the scalar boundary (H). The review
found no observable difference for H in the shipped case table. The
synthetic data tests the helper's refusal and the adjacent valid result.
The [per-file sweep](oracle/mutation-counts.tsv) has a separate
[reason for each surviving edit](mutation-survivors.tsv).

## First review on compiler update 3

The review covered `aa1a78cb3`. I marked the provider and catalogue
partial, refreshed the shared code, then committed the Rust examples and
regression tests in `8514baff8` before changing the implementation. The
original K failed `test_intl_decode`, `test_intl_cache_iana` and
`test_intl_locales` under Pilot. The native public comparison stopped
at a difference between `reference.txt` and `integrated.txt`.

## Findings and regression checks

1. **Singleton collisions.** `intl_parse` gives decimal digits slots 0–9
   and folded letters slots 10–35. `test_intl_locales` covers the
   reported digit and letter pairs in both orders and repeated
   singletons. `audit_cases` in [probe.rs](oracle/probe.rs) compares
   validation and uppercasing. The generator also pairs each digit with
   its former collision.
2. **Transform variants.** Both the language ID and the ID in a
   transform collect a run of variants and check for duplicates after
   folding case. The transform uses spare key space without extending the
   base ID. The locale tests compare `en-t-en-1996-1996`, mixed case
   repeats, distinct variants and the review's longer example.
3. **Refusal order and text.** A trailing separator after the language
   now reports an invalid subtag. Duplicate variants take precedence over
   later extension errors. A one-byte invalid singleton reports an
   invalid extension. [render.rs](oracle/pack/render.rs) obtains the error
   class from Rust for every example in the report. The native probe and
   generator compare the complete diagnostic. The generator also found
   that ICU skips invalid 2–8 byte parts in an ordinary extension when at
   least one valid part remains. `test_intl_locales_extensions` covers
   this rule, including a NUL and a repeated singleton.
4. **IANA checksum.** `intl_open` checks the checksum presence bit
   after reading the IANA data and before opening the case map. A zero
   checksum and a missing checksum are distinct. The packer makes two
   providers from valid payloads. `absent.bin` exercises the precise
   missing-checksum error and `minimal.bin` opens successfully.
   `test_intl_cache_iana` and `audit_cases` exercise both.
5. **Number marker lookup and errors.** K canonicalizes the number key
   and folds the ISO code to uppercase for diagnostics. The adapter
   renders the public error from the K result. The first missing marker
   in the reported standard currency case has hash `a3432d0a`, which
   identifies `CurrencyDecimalSymbolsV1`. K tries the currency-specific
   symbols before generic decimal fallback and distinguishes a missing
   marker from an absent identifier. Compact formatting resolves decimal
   data before plural rules. The minimal provider exercises decimal,
   percent and two currency displays across all three notations, for
   both validation and formatting. This includes `en-us-x-foo` and
   `usd`, which must print `en-US` and `USD`.
6. **Wide Postcard counts.** `intl_sequence` reads a 64-bit count.
   Every element consumes at least one byte, so a count above the slice
   limit cannot exhaust its loop before the input fails. K walks the
   available prefix and preserves the first decoding error. Byte spans
   still use checked lengths. [blob.rs](oracle/blob.rs) includes the
   three reported prefixes. `test_intl_decode` checks their status codes
   and the generator compares error strings at both constructors.
7. **Surviving changes.** `test_intl_cache_compaction` fills a FIFO,
   interleaves another category and checks the retained bytes, row
   offsets, capacity and counters through two evictions. The locale
   tests check lengths eight and nine. `test_intl_case_delta_bounds`
   covers a delta equal to and larger than the scalar. The
   [targeted mutations](oracle/mutations.tsv) now include M7, M9 and M10.
   M2 is equivalent because the payload loop consumes at least one
   length byte per iteration after the header, so adding two to its
   index cannot overflow. M1 is covered by the full formatter. The
   review already found M3–M6 and M8 rejected. The separate
   [sweep](oracle/sweep.sh) runs on every implementation file. See
   [counts](oracle/mutation-counts.tsv) and [individual explanations](mutation-survivors.tsv).
8. **Large locale keys.** `intl_order` heap-sorts source offsets in the
   caller's output buffer. Each item including its hyphen occupies at
   least four bytes. Emission leaves room for every unread offset. The
   sort costs O(n log n) subtag comparisons. Unicode keywords keep the
   first value for each of 36 × 26 possible keys in a bounded table.
   [grammar.rs](oracle/grammar.rs) validates 500 and 2,000 descending
   variants and checks both resulting keys against ascending order.
   Timing is diagnostic because the host is shared.

## Independent checks

Run the commands in [README.md](README.md). The full check compares
generated cases via a pipe between two separately built consumers. The
reference uses the original crate and ICU. The adapter uses K. Both
consume the same seed. For accepted tags they compare date and number
keys. For decoded frames they compare counts and breakdown rows. The
consumer first checks descending byte totals, then normalizes ties for
comparison because the Rust HashMap has no stable tie order. This
normalization runs only in the test. The adapter contains no Serde
decoder. All four vendored base files must match the newest snapshot.

[Fault injection](oracle/adapter/faults.py) edits only a scratch copy.
Its control must reproduce the full public trace. Each early return
then runs separately against that trace. This includes the two entries
the auditor bypassed, `from_bytes` and `format_number`. The runner reads
test names from the original Rust sources and counts passed cases per
package from Cargo output.

## Mutation results

The sweep used seed 1 and the default maximum of 40 changes per file.
All 25 unmodified copies passed. Four files had no eligible sites.
The tool reported zero timeouts and exited with status 1 for survivors.

| Files | Seeded | Rejected | Survived |
|---|---:|---:|---:|
| Local implementation | 720 | 695 | 25 |
| Vendored base | 120 | 32 | 88 |
| Static zone data | 0 | 0 | 0 |
| Total | 840 | 727 | 113 |

I reran the affected files after adding tests and independently replayed
all 113 remaining changes against the final joined implementation.
Of those, 87 are in shared helpers unreachable from Intl. The other 26
have equivalent outcomes under the documented interface. The sweep
samples sites. Its results do not imply that every possible change to
the implementation is observable.

## First review export results

On Linux x86-64 with compiler `2f0700f0`, all 194 groups passed on each
of the four backends. The full check rejected 93 targeted K changes
and 30 adapter bypasses. Four catalogue tests and one collator test
passed unchanged. The two consumers agreed on 4,686 public results,
8,400 calendar results and one million cases at each of the three
parser entry points. All comparisons included errors. The sorted
variant check measured 143 µs at 500 variants and 652 µs at 2,000
for K, about 4.6 times the cost for four times the input. Rust measured
58 µs and 384 µs in the same run.

[Evidence](evidence.json) records the commands, pins and counts.
[Research](research.md) gives the benchmark and limitations. The
standalone native and Wasm builds also passed without a reference
tree. macOS and the coordinator's independent re-audit remain unverified.
