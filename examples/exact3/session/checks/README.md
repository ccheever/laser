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
ses_fault_save with its row index under the same exclusive borrow.
K allocates the status, word, body and ordered header ranges in two
additional zeroed loans. The caller reports the combined byte length
of all header names and values. Retry a short loan (-1) with larger
backing, preserving both prefixes. An invalid size or rule returns -2.

Append header pairs in order with ses_fault_header. A failed append
does not advance the count. ses_fault_view refuses an unfinished or
released slot with u64::MAX. Field zero returns the status in the
upper word and header count in the lower. The remaining fields give
byte offset and length in the same order. Field 1 is the diagnostic
word, 2 the body and 3 onward the alternating header names and values.
No view survives release. Rust constructs a public Reply at delivery.

Drain ses_fault_drain to zero after each arm. For each nonzero result
the low word names a retired rule. An upper word of 1 requests its
unmet error before releasing its payload. ses_fault_slot resolves the
payload. Call ses_fault_release once to return its ranges to the free
list. K selects the first block with sufficient room for both the
header offsets and the bytes. The trie retains retired rule indices,
which no longer grant access to data after release.

ses_fault_select chooses an exact call source or the longest live
fetch prefix with method priority. It gives the chosen rule and
reply or a miss. Complete a selection synchronously, once, under the
same exclusive borrow. ses_fault_finish reports a hit index on
admission, zero on refusal and -1 for no matching open delivery.
Refusal preserves credit. ses_fault_error writes the refusal or unmet
text. At end, walk ses_fault_next from zero and order the diagnostic
byte ranges with ses_fault_order. Release all storage when the run
ends. No row index is a reusable cross-session ticket.
