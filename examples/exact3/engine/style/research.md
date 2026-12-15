# Style reader findings

## Outcomes and misses

The [evidence](evidence.json) records 50 replay tests, including 43
Rust-generated cases and seven tests of private boundaries. All ran on
native O3, native ASan/UBSan, Pilot and Wasm. The suite rejected 25
source mutations. Both targets passed the Lean gate with 929 approved
sites and 697 residual sites per target. A residual is not a proof.

A temporary workspace replaces all four style modules, keeps the seven
original tests, runs the five exact-engine-origin-development tests and
adds five unchanged session style_origins tests. A separate program
serializes six complete mounted traces for both implementations. These
cover a shared condition, folded state and theme mode across two
revisions. The two streams matched byte for byte. Large omissions are
exercised by the original size and deliberate scan tests up to 512
nodes or dials. Pilot gets compact compiler records, since repeated
whole-slice copies and the step budget make the largest workspace
fixture impractical there. The Rust vectors cover verdicts and visits
for corrupt records. They do not compare every diagnostic string.

The first three-arm replay of the larger batch returned 39/40. The
failure was test_es_property_3 on the misspelling opac. Inserting a
closer name displaced the first of two tied names behind the second.
Shifting the suffix on insertion restored lexical order. Seeded edits
now catch that tie, extra visits, guard disagreement, malformed range
bounds, altered bytecode decoding and incorrect acknowledgement of
read requests. No exhaustive malformed-JSON or allocation-failure
claim follows from those edits.

## Representation and dependencies

The immutable tape carries canonical token spans. Installation splits
the catalogue, checks the digest and stores each accepted omission in
25 cells with a separate key and deferred status. The private adapter
uses an empty JSON object to retain the Rust test's seed_scan switch.
Normal lookups use K. The selection continuation sends code offsets to
the engine and requests input reads only after a boolean completion.
An ancestor request advances the walk without recursive K. The file
comparison for selected token links decodes escapes before comparing
positions.

Base snapshot 002 supplies UTF-8, integer and float conversion, JSON
and SHA. The JSON tape and style writers are unchanged copies from
engine/style/api. The plan lane supplies types, reader, entry, layout
and instruction decoder. After the merge at a4758abd its committed
layout replaced the local projection. property.lsrk still carries a
compact projection of kernel/tables/schema.json. The schema owner's
generated ROM needs checkout inputs. The portable library builds from
committed K alone.

A joined source retains shared private records and works with explicit
targets. Native integer-only record imports do not cover the borrowed
views or remove that join. The adapter retains backing allocations,
serde_json views, contract location decoding, Plan::decode, row_json,
compiled snapshots, eval_at, diagnostics and typed result construction.
There is no upstream K development snapshot service yet. Duplicate keys,
noncanonical JSON, diagnostic precedence and text for malformed typed
fields remain weak areas. Those boundaries keep all production rows
partial.

The generator initially reported "Lean certify gate failed on gen
(41 residual site(s))" in a probe missing base text. Supplying that
dependency fixed plan_utf8 and plan_reader_str. The first native test
failed with "ld64.lld: error: undefined symbol: printf". Removing
-fuse-ld=lld via CCC_OVERRIDE_OPTIONS for Laser commands alone fixed
the macOS SDK link. The first offline Cargo attempt failed with
"can't checkout from 'https://github.com/expo/ibex3': you are in the
offline mode (--offline)". One locked fetch populated the cache.
Subsequent oracle and integration runs used offline locked Cargo.

## Baseline

The [nine pairs](oracle/timing.txt) alternate the order of optimized
Rust and K on 50,000 valid schema hits. Medians were 4.19 ms and
25.43 ms respectively with identical checksums. The K arm includes a
binding call and UTF-8 validation. Combined process peak RSS was
2,097,152 bytes from macOS time -l. The samples measure schema lookup
and cannot attribute memory to either arm.
