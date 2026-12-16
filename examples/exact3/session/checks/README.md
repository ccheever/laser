# Session assertions

See [the writer plan](../PLAN.md), [the lead report](../REPORT.md)
and [the study](../research.md). The K in [source order](sources.order)
is a single module. The local debug byte and word helpers belong at the
end of the syntax provider in scratch. The build in oracle/run.py
shows the exact imports, snapshot checks and join.

## Request bodies

The caller lends a u64 tape, decoded bytes and output bytes for one
assertion. Ask ses_body_storage for conservative lengths and lend
initialized storage. ses_body_parse takes UTF-8. ses_parse_expected
also accepts the absent case. A negative result means the call needs
more space (-1) or its typed text was invalid UTF-8 (-2). The low u32
of a nonnegative result names the published byte prefix. The high word
is 0 for a body, 1 for invalid JSON and 2 for an unsupported value. A
zero-length success is absent. Errors include the text. Reuse all
scratch after copying the prefix. Neither an incomplete parse nor a
short write publishes part of a body.

The canonical packet uses little-endian lengths. Null and the two
booleans are tags 0, 1 and 2. Strings use 3 followed by a u32 byte
length and bytes. A decimal uses 4 followed by a length-prefixed signed
coefficient and an i64 scale. Arrays and objects use 5 and 6 followed by
a u32 count. Object keys precede their values in decoded UTF-8 order.
Tags 7 through 11 keep externally constructed serde_json scalar payloads
distinct from parsed request numbers and containers. These can enter
through Rust's public Body constructor. ses_float_key unifies signed
floating zero only for this projection.

The public enum visitor borrows each field as a SesBody. For
ses_checks_field, first is the output cursor, count the container
length and scale the decimal exponent. Tag 12 denotes a key with no
tag byte of its own. K checks capacity before writing any bytes and
returns the next cursor. The adapter uses the same function for
externally constructed Scalar values. The independent oracle retains
the Rust packet writer. For Display, lend ses_checks_chunk up to one
byte beyond the destination length, always starting at a scalar
boundary. K exposes only whole scalars and the Rust formatter writes
the returned prefix. This supports a message longer than one loan.

ses_matches_request receives the expected packet, actual count and
the first request's fields. No second request can affect the decision
except by its presence. A result of 1 matches and 0 misses. Unsupported
actual bodies return the same typed error as the parser. Invalid UTF-8
or malformed JSON misses. An empty body and a JSON null have different
rules when no expectation was provided.

## Fault table

One exclusive owner lends zeroed u32 rows and method bytes for the
run. Preserve their prefixes on growth. ses_failure_step translates
engine failure tags to the contract operation, kind and count.
ses_failure_reply writes UTF-8 message bytes. The bridge projects the
engine variants and name. The selector uses Contract Step tags 9 through
12 for answer, fail fetch, fail call and pass. ses_fault_arm returns
-1 for a short loan, -2 for misuse, 0 for another step, 1 for a pass
and a row index for an installed rule. ses_fault_word gives the
diagnostic text. For a new rule the bridge passes slot zero and calls
ses_checks_save with its row index under the same exclusive borrow.
K allocates the status, word, body and ordered header ranges in two
additional zeroed loans. The caller lends individual header lengths.
K totals them and renders the diagnostic from the stored rule. Retry a short loan (-1) with larger
backing, preserving both prefixes. An invalid size or rule returns -2.

Append header pairs in order with ses_fault_header. A failed append
does not advance the count. ses_fault_view refuses an unfinished or
released slot with u64::MAX. Field zero returns the status in the
upper word and header count in the lower. The remaining fields give
byte offset and length in the same order. Field 1 is the diagnostic
word, 2 the body and 3 onward the alternating header names and values.
No view survives release. Rust constructs a public Reply at delivery.

Call ses_checks_retire after each arm. It runs ses_fault_drain to zero. For each nonzero result
the low word names a retired rule. An upper word of 1 requests its
unmet error before releasing its payload. ses_fault_slot resolves the
payload. K calls ses_fault_release once to return the ranges to the free
list. K selects the first block with sufficient room for both the
header offsets and the bytes. The trie retains retired rule indices,
which no longer grant access to data after release.

ses_fault_select chooses an exact call source or the longest live
fetch prefix with method priority. It gives the chosen rule and
reply or a miss. Complete a selection synchronously, once, under the
same exclusive borrow. ses_fault_finish reports a hit index on
admission, zero on refusal and -1 for no matching open delivery.
Refusal preserves credit. ses_fault_error writes the refusal or unmet
text. At handoff, ses_checks_unmet walks ses_fault_next and orders
the diagnostic ranges with ses_fault_order. Release all storage when the run
ends. No row index is a reusable cross-session ticket.

## Public surface and ownership

| Rust path or item | K entry or representation | Owner and lifetime |
|---|---|---|
| request_json::Body, Scalar, Number, Array, Object | SesBody, ses_body_view, ses_body_member, ses_checks_node | One assertion owns the tape, decoded bytes and canonical packet. Borrow children until that assertion retires. |
| Body::parse | ses_body_parse | The parser publishes one complete document or an error. Discard scratch on refusal. |
| Body::eq | ses_body_equal, ses_checks_field, ses_float_key | The caller retains both packet loans for this comparison only. |
| request_json::Error, Invalid, Unsupported, Display | SesJsonError, SesBodyError, ses_body_error_store, ses_body_error_display, ses_checks_chunk | One error owns the published UTF-8 prefix. Rust presents the public variants and formatter. |
| parse_expected | ses_parse_expected | The assertion owns presence and any diagnostic prefix. |
| matches_request | ses_matches_request | Issued work is borrowed. The checker owns matching and failure precedence. |
| test_faults::Failure, Fetch, Call, reply, step | tags 0–7, ses_failure_reply, ses_failure_step | Copy the tag. The receiver owns the typed projection and its bytes. |
| Hit, work, reply | SesHit, ses_hit_append, ses_hit_next | One accepted delivery publishes both handles together. Keep the engine payloads alive through the final handoff. |
| Faults, Default, Clone, lock | one zero-initialized table per run | The platform supplies Arc and the mutex. Clones share one table. |
| Table, Default, arm | ses_fault_arm, ses_checks_save, ses_fault_header, ses_checks_retire | The table owns trie paths, methods, credit, payloads and retirement. Replacement preserves unmet errors before release. |
| Table::deliver | ses_checks_begin, SesDoor, ses_checks_end | Keep the lock over the synchronous callback. Consume the completion once. Only acceptance spends credit. |
| Table::hits, errors, carrier_asks | SesHit, SesSpan, ses_errors_add, ses_errors_read, SesAskCount, ses_asks_observe, ses_asks_read, ses_checks_total | Table retains ordered outputs and the live carrier count until the driver takes them. |
| Table::unmet | ses_checks_unmet | Repeated reads borrow live rules and produce a fresh sorted list. |
| cfg(test) Counts, arm, lookup, seed | table counters at the two trie roots and the extra lookup in the test overlay | Test instrumentation remains Rust. |

Run `./check.sh replay` for the frozen vectors, `./check.sh k-only` for
both target builds and portable execution, `./check.sh` for the Rust
comparison and integration controls, and `./check.sh bench` for paired
timings. The Rust project is copied before installing any bindings.
See [coverage](coverage.csv) for landed scope.

## Delivery and output loans

`ses_checks_begin` chooses the rule and publishes one ticket and reply
handle through the shared door. The host calls state.test_delivery once
under the lock. Pass its answer to `ses_checks_end` with the same ticket.
A short hit loan (-4), temporary message (-3) or error loan (-1) leaves
the selection open. Grow that loan and resubmit the same answer. K
checks the ticket and slot, commits refusal bytes or spends one credit,
and publishes both handles on a positive event. A complete drain allows
the next hit to restart at index one. Protocol errors return -2.

Rust keeps typed Work and Reply objects alive together. K owns the
one-based pair directory, published count and reader cursor. Independent
borrowers start ses_checks_next at their observed count. The driver
takes the complete sequence only after settling. For diagnostics,
ses_checks_log stores the rendered bytes before a payload is released.
ses_checks_read reads by zero-based index. Keep both directories and
their byte backing through the run. Word zero is the published count.
Only K interprets it. ses_checks_count checks the stored extent before
returning it, and ses_checks_take retires the prefix only after the
consumer has observed all rows. The payload index for a hit is the
event returned by K. The host keeps the typed engine objects until
that event is drained. The shared SesAskCount record persists through
each fallback. ses_checks_asks commits a counted observation and
ses_checks_total reads the value at handoff.
An empty directory may start with no storage. On -1 grow the loan and
retry with its intact prefix. A trap discards the run. The host holds
the mutex across each update and invokes the external callback.

The Rust enum projection walks the completed tape using ses_checks_node.
The generated SesBody record carries tag, first, count and signed
scale. Two more words carry the key and sibling link. The generated
SesBodyError record carries the nested SesJsonError and exact prefix
size. Refusal leaves the previous record intact.
The byte packet remains the comparison representation. A short parse
loan can be retried from the original input. ses_checks_grow limits the
next allocation to the smaller of the loan bound and twice the current
length plus 64, using wide arithmetic. A zero result means no growth.

## Reproduction and scaffolding

Use the pinned compiler, Lean checker, Rust toolchain, both pins and
the repository environment described in [PORTING.md](../../PORTING.md).
The Rust checks use a disposable copy of RUST_TREE and Cargo offline
with the workspace lock. Only the scratch modules, call sites and
manifests receive the adapter. Test sources remain the originals.

Both `./check.sh` and `./check.sh compare` run the unfiltered stock and
linked suites. The comparison requires identical failure lists and
pass, failure and ignore counts with the corresponding libtest exit
codes. A raw failure still blocks rung 3. [Evidence](evidence.json)
retains both controls. Each suite has one parent test thread to limit
contention. The generated binding probe skips calls, overwrites their
returned values and exercises per-entry stock substitutions against
a second valid input. See [the probe](oracle/skip.rs).

The [original sweep](oracle/sweeps/manifest.json) and
[targeted results](oracle/targeted.json) use their original source order,
scripts, vectors and compiler. The check reconstructs their isolated
input graph, verifies the hashes and checks the recorded survivors.
Additional operations call that graph in one direction. Each has its
own file, tests and manifest. Run `python3 -B oracle/extensions.py handoff`
or substitute `encoding` after changing the corresponding file or tests. This runs kmutate with a single
worker, a dev Wasm replay first and the file's full replay for survivors.
The runner checks for an unchanged manifest before scheduling work.
Run `python3 -B oracle/join.py` for a separate combined library check.
The five [equivalent edits](mutation-survivors.tsv) have no observable
effect on a valid table, tape or cursor. The separate regression covers
the two missed guards in the original delivery sample.

| Handwritten scaffolding | Physical lines |
|---|---:|
| Oracle, tests, benchmarks and scripts in oracle/ | 3,162 |
| Adapter in oracle/adapter/ | 960 |
| Oracle packet projection in oracle/pack.rs | 46 |
| check.sh and environment.sh | 36 |

These counts include blank lines in Python, Rust, JavaScript, K test
sources and shell files. Data, vendor files, generated bindings and
all scaffolding are excluded from port coverage.
