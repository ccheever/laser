# Exact3 JS Intl

Experimental K port of exact-js-intl-catalogue. The following is the
interface plan. See coverage.csv for what has actually passed. Every K
name below has prefix `intl_` unless qualified by a file. Inputs are
borrowed for one call. Text crosses as validated UTF-8, binary64 as raw
u64, indices and lengths as u32, byte totals and build counts as u64.

| Rust public item | K counterpart | State and publication |
|---|---|---|
| lib.rs modules blob, catalogue and all their reexports | blob.lsrk, catalogue.lsrk and the entries below | No extra state |
| BlobBuilder, Default, new | builder, init | Empty K builder |
| register_marker | register | K keeps first singleton flag |
| insert_entry | insert | K interns bytes, preserves first checksum and overwrites equal keys |
| finish | finish | K writes deterministic EXICU02. Caller publishes only on success and releases builder storage |
| PostcardBlobProvider, from_bytes | provider, decode | K validates and indexes immutable wire bytes. Caller keeps bytes and index alive together |
| marker_count, unique_payload_count | counts | K reads distinct marker and physical payload counts |
| marker_byte_breakdown | breakdown | K orders by unique payload byte totals. Caller takes rows |
| DynamicDataProvider<BufferMarker>::load_data | load | K selects payload and metadata. Caller takes response copy |
| MAX_FORMATTER_CACHE_ENTRIES | CAP | K constant 64 per category |
| NumberStyle (Decimal, Percent, Currency with code and display) | style 0..2, code bytes, display | Caller owns input |
| NumberNotation (Standard, CompactShort, CompactLong), Default | notation 0..2 | Standard by default |
| CurrencyDisplay (Symbol, NarrowSymbol, Code) | display 0..2 | Caller option |
| NumberOptions, Default, style, notation, use_grouping, min_fraction_digits, max_fraction_digits | number options, fractions, equal | Decimal, standard, grouped, both absent (256). K resolves precision separately from cache key |
| StyleLength (Full, Long, Medium, Short) | length 1..4 | Zero absent |
| DateTimeOptions, Default, date_style, time_style, time_zone | date options, fieldset | Medium date, no time or zone by default |
| PluralKind (Cardinal, Ordinal) | kind 0..1 | Caller option |
| ListKind (Conjunction, Disjunction, Unit), ListWidth (Long, Short, Narrow) | kind and width 0..2 | Caller options |
| RelativeUnit (Second, Minute, Hour, Day, Week, Month, Quarter, Year), RelativeWidth (Long, Short, Narrow), RelativeNumeric (Always, Auto) | unit 0..7, width 0..2, numeric 0..1 | Caller options |
| IntlCatalogue, from_postcard, provider | catalogue, open, provider | One K session owns immutable provider, IANA and case data, and five FIFO caches |
| formatter_builds, cache_len | builds, lengths | K counts successful misses and occupancy |
| validate_locale | locale | K parses BCP 47 |
| validate_number_options, validate_datetime_options, validate_plural_options, validate_list_options | ensure | K validates keys, builds and evicts only on success |
| format_number | number, scaled | K converts, scales and rounds before rendering |
| format_datetime | datetime | K resolves local time and fieldset |
| select_plural | plural | K selects category |
| format_list | list | K interpolates list patterns |
| format_relative_time | relative | K resolves unit, width and numeric mode |
| to_locale_upper_case, to_locale_lower_case | case | K maps text in locale context |

K returns expected failures as status values. Discard unpublished work
after a trap. The caller supplies destination capacity and releases
published output. No process-global mutable data. Rust oracle and adapter
are scaffolding (initially zero lines). Run `./check.sh` in the lane
environment. The baseline workload will use the same binary64 inputs
and percent precision on both sides, comparing output bytes before timing
paired alternating batches. Report raw elapsed time and process peak RSS.
