# Gateway correctness evidence — Draft

[observed] `bench.py build`, `differential.py`, `history_matrix.py`, `guard.py`
and `audit.py` reproduce the receipts under `recorded/`. All correctness runs
are untimed, including the held-out messages. The current binary hashes agree
across the differential, history matrix, ISA audit and final build receipt.
This is executable evidence, without a universal correctness theorem.

## Valid bytes and state

[observed] All 102 frozen messages on six connections were replayed in connection
order against pinned zlib-ng 2.2.5, system zlib 1.2.12, and `block_oracle.py`.
Every returned byte and every logical carried-history byte agrees with the frozen
originals and both libraries. Fifty-one messages belong to each split; 90 need
carried history. Candidate replay uses five source/output alignments and two
unused fills: 1,020 calls. Scratch, unavailable history and output suffix contents
vary; source immutability and source/output/state/scratch canaries are checked.

[observed] The independent oracle is a bit-at-a-time grammar with canonical-code
maps, no candidate reservoir/table/copy code, and increasing-byte LZ77 matches.
It implements header/window/tree/repeat/extent/cap checks independently. Stock
adapters expose status, consumption, output, `data_type` and `GetDictionary`;
they never participate in candidate decoding. Checksum validation/accumulation
is disabled in both stock libraries as in the registered timing arm.

## Malformed, generated and memory cases

[observed] `recorded/differential.json` records 14,757 directed/generated/mutated
cases: 7,309 acceptances and 7,448 refusals, with zero unexpected disagreements
between C and the independent grammar. This includes truncations at **every byte**
of parity-base messages 00, 01, 02 and 14 (2,515 prefixes), 7,384 single-bit flips
(all bits of the three small packets and 4,096 deterministic READY positions),
and 2,048 random short block strings. Valid compression families cover 160
messages across levels 0–9, windows 9–15, default/fixed/Huffman-only/RLE strategies,
with exact, spare and one-short capacities. The directed overlap matrix covers
64 distances × 12 lengths × three capacities, including 1–7 byte recurrence seeds.

[observed] Directed trees cover stored/fixed/dynamic blocks; oversubscribed and
incomplete precode/literal/distance sets; invalid/empty slots; empty distance
used/unused; missing EOB; repeat-16 without previous length; repeat overflow;
repeat across alphabets; HLIT 287; reserved length/distance symbols; malformed
headers; repeated headers; stored LEN mismatch; missing flush/trailing bytes;
BFINAL and a completed final zlib stream; output exhaustion; and advertised-window
violations. Positive witnesses retain nonzero stored padding, multiple flushes,
one-symbol trees, and length 284 + extra 31 = 258.

[observed] `recorded/history-matrix.json` adds 12,150 state/cap cases: 6,570 accept
and 5,580 refuse. Incoming rings deliberately wrap to next-index 10, with windows
256, 512, 1,024, 4,096 and 32,768. Distances cover small-copy boundaries through
32,768; prefix lengths 0/1/7/16/257 force history/output crossings; match lengths
3–258 and exact/spare/one-short caps cover both fast and exact paths. Successful
output and history agree with both stocks (13,140 comparisons). Stock dictionaries
may retain more than CINFO advertises; these smaller-window comparisons project
their last window-limit bytes. The frozen corpus uses full 32 KiB windows, where
the complete histories agree without that projection.

[observed] Every one of the 13,028 strict refusals across these two suites is
followed by a poisoned-state retry, which refuses. Three extra admission tests
pass null input/output pointers with n/cap over 16 MiB or insufficient scratch;
they refuse before dereference. Reset/replay succeeds independently afterward.
`guard.py` makes 4,888 calls with exact-start/exact-end source and output guard
pages, including all 102 frozen messages at both endpoints. The history matrix
adds 714 exact-end guard calls: **5,602**, with zero faults. No extra readable
input or writable output slack is granted by these tests. Normal benchmark cap
is output size+1, matching the incumbent protocol; exact-cap success is separately
verified. Canary, content, status, output and history checks find zero failures.

## Every observed strict-refusal / stock-acceptance class

[observed] The following are **per stock library**, identical for zlib-ng/system
on these tests (`stock_acceptance_exception_reasons` in the differential receipt).
Strict refusals use the same output cap for stock. A nonerror streaming prefix is
reported separately: it does not mean the stock decoder recognized a complete
valid gateway packet. Successful candidate comparisons give stock cap+1 so stock
can parse the boundary even when output exactly fills the candidate cap.

| Independent refusal reason | Stock full-extent nonerror outcome | Count |
|---|---|---:|
| BFINAL=1 outside open-stream profile | completed final stream / pending prefix | 8 / 23 |
| Truncated grammar / absent boundary | pending prefix / ended nonfinal block | 2,623 / 1 |
| Distance exceeds advertised CINFO window | ended nonfinal block | 1 |
| Empty invalid precode | pending prefix | 4 |
| Missing terminal empty stored sync flush | ended nonfinal block | 3 |

[observed] These cover the directed final/missing-flush/trailing-byte/window
witnesses and the corresponding truncation, bit-flip and random-byte mutations.
Oversubscribed sets, invalid used codes, distances beyond available history and
insufficient cap yielded no additional full-extent stock-acceptance class under
the same cap. This is an inventory of tested classes, not an exhaustive theorem.

[observed] In the other direction, the registered contract allows dynamic HDIST
31/32 with unused reserved slots and a valid EOB-only body. Both stock libraries
refuse that header; C and the independent grammar accept two witnesses. The
contract says to refuse *actual use* of distance 30/31. This expected difference
is explicit in `contract_accepts_stock_refuses`, and is not silently removed to
make stock agreement look complete.
