# Studio API

The table describes the portable interface. The K codec owns the schema,
validates input, assigns storage and publishes an ordered UTF-8 document
on success. Callers lend input and output for one call, retain returned
documents and discard unpublished storage on failure. See coverage.csv
for actual progress. The implementing studio owns scheduling and live hosts.

| Rust | K schema or entry | Owner |
|---|---|---|
| Applied (Kept, Reopen, Replayed) | st_applied | host result copied into an edit |
| Revision | st_string | UTF-8 in caller document |
| Scenario (name, host, url, prefix, fixture, reads, cached) | st_scenario | declaration |
| Input (Press, Type, Back) | st_input | prefix or operation |
| Answer (method, url, reply), Reply (Response, Failed) | st_answer, st_reply | scenario fixture |
| Read (Texts, Style), Seen (Texts, Style) | st_read, st_seen | scenario and preview respectively |
| Preview (url, seen), Made (preview, design) | st_preview, st_made | card or cached declaration |
| Bounds (live, refreshes), Bounds::DECLARED | st_bounds, st_declared | board, portable u64 counts |
| Board (design, bounds, cards), Card (name, host, live, refreshing, preview, current, refused) | st_board, st_card | snapshot |
| Op (Declare, Select, Deselect, Input, Edit, Tick, Read) | st_op | caller |
| Said (Board, Edited, Ticked) | st_said | host response |
| Refused (code, message, fix), Refused::new | st_refused, st_new | error result |
| Code (Unknown, Declared, NoHost, LiveBound, NotReproduced, Edit) | st_code | refusal |
| Studio::call | st_call | client lends operation, implementer supplies one result |

Run `./check.sh` from here. The benchmark compares constructing and
serializing a refusal, alternating optimized implementations and checking bytes.
