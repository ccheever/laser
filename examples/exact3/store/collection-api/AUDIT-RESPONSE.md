# Collection API audit response

The independent review of 513a16a27 confirmed 13 complete source files
and nine replayed test files at rung 3. It found gaps in the checks.
It found no different public result between the port and stock Rust.

## F1. A Rust fallback could hide behind another K caller

The old check disabled each exported entry in turn. Restoring the Rust
body of FormatRange::reads left is_valid calling ca_format_query, so
the entry check still observed a difference.

[sites.py](oracle/adapter/sites.py) now marks each call in the assembled
adapter before compilation. [sites.txt](oracle/adapter/sites.txt) fixes
the expected inventory independently of that scan. The 34 source sites
become 44 selectable calls after expanding the primitive reader and
writer for six types each. The two calls inside digest_id have separate
occurrence numbers. The probe exercises both digest phases, both
FormatRange predicates, the two envelope directions, map edits and
cardinality, session admission and subsequent operations, typed and
primitive reads and writes.

[bypass.py](oracle/adapter/bypass.py) requires the ordinary client to
match stock output, then runs a separate process for each entry and
each site. An unchanged successful answer fails the check. Deleting a
call before instrumentation also fails the inventory comparison.
For S1 the check makes a separate scratch workspace, replaces reads
after instrumentation with its body from the pinned Rust source and
compiles it. The seeded client must match stock. The entry skip must
still change the result, while skipping reads alone must have no effect.
That last outcome is the failure the ordinary site check now rejects.

## F2. A wrong envelope tag could be reported as a short packet

The client compares structural and checked Batch and Receipt decoding.
Rust gave the following structural results for the new inputs.

| Bytes | Batch | Receipt |
|---|---|---|
| 01 02 | Tag | Tag |
| 01 01 | Length | Tag |
| 01 08 | Tag | Length |
| 01 | Length | Length |
| 00 02 | Version | Version |

The earlier vectors exercised a closed packet decoder. The new
`test_ca_envelope_tag_before_payload` calls the open Record state machine
directly. It distinguishes a missing tag from a wrong tag, requires a
matching tag to request the payload and checks version precedence.
The m7 change from 103 to 102 fails this test.

## F3. Duplicate of the first field needed a direct K test

`test_ca_duplicate_in_first_field_precedes_zero` first accepts 42, 41,
43. It then rejects 42, 42, 43 and 42, 42, 0 with the number 42 and
collection 7. Starting the search at index one fails this test.

## Other reviewer mutations

[reviewer.py](oracle/reviewer.py) runs each unmodified group first.
It requires a named failing test for every changed program, so a syntax
error cannot satisfy this check.

| Fault | Test in the three-arm check |
|---|---|
| m1, leading zero | `test_ca_seeded_one_edit_number_lexemes_are_refused` |
| m2, odd quotient tie | `test_ca_rounding_tie_parity` |
| m3, rollback error kind | `test_ca_seeded_incompatible_format_range_requires_staged_recovery` |
| m4, first field | `test_ca_duplicate_in_first_field_precedes_zero` |
| m5, checked multiplication | `test_ca_permanent_field_numbers_are_order_independent` |
| m6, exact remaining count | `test_ca_sequence_exact_remaining` |
| m7, tag error kind | `test_ca_envelope_tag_before_payload` |
| m8, overflow sentinel | `test_ca_exponent_saturates_at_infinity` |

For m2 the decimal 11623350096792203750e-4 rounds to bits
`4310848cd5729dd2`. The test includes both adjacent decimal units
and the even-quotient tie 11623350096792201250e-4. For m8 the public
conversion rejects both infinity and NaN. The private routine promises
a specific infinity sentinel. The test checks the last finite exponent
and the next one with a nonzero low significand bit. Delaying overflow
changes that sentinel, even though the public refusal is unchanged.

## Additional per-file mutations

The sample now uses seed 1 and two candidates per eligible file. The
runner joins the implementation in the temporary copy, builds it with
Lean for Wasm, runs exported tests and replays the committed Rust
vectors. [oracle/guards](oracle/guards) holds the extra tests for each
implementation. The three-arm supplemental program runs their union.

| Sampled change | What now distinguishes it |
|---|---|
| forward.lsrk, defer only codes greater than 211 | Truncation fails immediately. A Boolean with the wrong tag defers error 211 until the field count is known. A short row loses the field number. A full row reports field 73. |
| source.lsrk, drop position type and order check | Rust regenerates four two-row examples with distinct keys and matching advertised order. Only strictly increasing unsigned positions pass. Equal, decreasing and signed positions fail. |
| codec.lsrk, skip the standalone Mark writer | Compare both coverage tags, the nested DeltaEdit variant and the short output prefix. The stock client writes and reads the same records. |
| evolution.lsrk, always ask for sourced status | Query both predicates on both durability classes in K and on the public client. |
| generic.lsrk, always charge the left side of the directory | Check all five split positions in a four-entry directory plus a split that grows it. |
| layout.lsrk, append bytes even for an absent list | Check local adoption with and without a field list. A canary immediately beyond the new value and operation detects writes beyond the loan. |
| projection.lsrk, omit the position-key operation | Check the complete encoding for unsigned key 42, then an empty primary key refusal and the distinct prefix operation. |
| session.lsrk, treat code 13 as an invalid write | Leave exactly enough space for the stage. A valid row needs a retry when projection runs out of space. A bad shape at the same capacity returns InvalidWrite. |
| view.lsrk, omit the served-window operation | The empty window succeeds on a served plan. The same window fails without a position slot. |
| storage.lsrk, invert the local flag of the temporary layout | The edit reads only fields and adopt from this temporary record. The continuation independently saves allow_local. Exercise nonlocal, local and adopting edits and check the saved flag and probe phase. |
| bulk.lsrk, select the scalar copy for exactly 4,096 bytes | Compare dirty destination words and a lease one word short for 4,095, 4,096 and 4,097 bytes. The changed selector is equivalent at 4,096. |
| lib.lsrk, always validate from byte zero | Check empty input, ASCII through 0x7f and valid and invalid sequences starting with or following ASCII. The prefix change is equivalent. |

[mutation-survivors.tsv](mutation-survivors.tsv) records the exact source
and reason for each equivalent result. A new survivor or a changed source
line with the same location and operator fails the sweep.


The storage mutation report shows two occurrences of the same operator
on line 68. I reconstructed both joined programs and compared the
compiler-keyed hashes to the sampled Wasm artifact. The changed
comparison was `args[1]!=0`, which feeds the unused local field.
Changing the comparison on `args[3]` instead would alter adoption, which
the flag test observes.

## Portability and scope

The compiler and Lean checker come from the supplied environment. The
check compares the compiler revision at entry and exit, checks the
coordinator pin file when available, and requires agreement with
LASER_PIN if it is absent. A mismatch or missing corroborating pin
failed the startup test. The effective stack limit is recorded. A host
with a smaller hard limit prints the fallback. Cargo artifacts come
from the pinned build's JSON output. All generated K required for the
build is committed.

The stale-base list has no entry for this directory. The preflight
matched the vendored text module to snapshot 006, the newest published
copy. The inventory still has one row per Rust file at the pin. The
updated notes identify the additional checks. No partial or untouched
row remains.

## Verification on compiler update 5

The Linux x86-64 run of `./check.sh --resume` passed from a clean
archive of 4393450d6 with Laser 91ed8193 and Rust 1.100.1. The ten
generated suites and targeted fault runs used results checked against
the same pin, inputs and log hashes. The per-file audit ran separately
from that archive and the full command verified its input hash. The
archive manifest matched before and after the checks. The K-only build
with no Rust tree configured produced identical joined K. I did not
rerun on macOS arm64.

- All 27 entry skips changed the client result or failed the client
  (10 and 17 respectively). All 44 individual site skips did the same
  (25 and 19). Only the deliberately restored Rust body in S1 made the
  reads skip unobservable while the shared entry skip changed output.
- Stock and integrated API tests passed 69 each. The dependent passed
  313 with 18 ignored. Each of four source and sequence comparisons
  agreed with Rust on one million generated inputs.
- The three arms agreed on 1,516 test executions. Both profiles matched
  all 19,589 vectors on native64 and wasm32. Each Wasm profile also
  passed 23 exported tests. All 30 earlier fault injections and eight
  reviewer mutations were detected.

[Generated evidence](evidence.json) records the inputs, test counts,
mutation outcomes, skips and Lean results. [Research notes](research.md)
describe the initial failures and how the archive was checked.
