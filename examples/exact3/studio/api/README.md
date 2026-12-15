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

Use st_codec with a root id from board.lsrk to read and publish a typed
document. Field order follows the Rust declarations. st_call takes phase
0 for the operation, 1 for the successful answer or 2 for refusal. A
nonnegative result is the published length. Retry -1 with a larger loan.
Discard invalid input on -2. st_new takes a zero-based code ordinal.

The adapter retains Rust field declarations and the abstract Studio trait.
Serde remote derives marshal those fields. K owns document acceptance and
canonical bytes, the constructor and the two bound values. This bridge
targets the session JSON stream. Other Serde formats and error wording
are untested. The session host plan has no Applied implementation here.
Its three tags live in board.lsrk.

Run `./check.sh bench` for the refusal baseline. Scaffolding comprises 113
lines of vectors, 35 of measurement, 60 of Rust bridge and build helpers,
34 of session client, 172 of Python and 11 of Node. The runner creates
bindings in scratch from the original type declarations. It adds the
already locked serde_json to the adapter's dependency list there.
