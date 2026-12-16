# Studio audit response

## Round 3 (audit of 3b5476346), compilers 9d7587d8 and 91ed8193

The row stays partial at rung 3. The wrong results are fixed; the named
remainder is serde_json's error text (below).

### S-new2 and S-new3 — ignored numbers and strings

serde skips an unknown member with IgnoredAny: the syntax and escapes
are checked, a number is not converted to f64 and the bytes of a
string are not checked as UTF-8. The K syntax pass (`st_valid`) no
longer runs `base_validate` over the whole input or `base_accept` on
numbers: `st_skip_string` checks escapes only and `st_atom` checks
number syntax only. Keys of visited objects, unknown ones included,
are still decoded (`st_identifier`), as serde decodes them. Vectors
40 to 49 of type 14 and 40 to 41 of type 17 carry `1e309`, `1e-999`,
`-1.0e+309`, a lone `\uD800`, an ignored `{"\ude00":1}`, a bad escape,
an invalid number and a visited key `\ude00`; test_st_ignored_octet
carries a raw `0xff` in an ignored string. The auditor observed K
refusing these inputs; the differential has found no difference since.

### S-new5 — deep ignored values

The delimiter stack is a byte arena (`opens`) with no depth bound and
each byte of the input is visited once, so time is linear in the
input. `oracle/compare.rs` times depths 512, 1000, 5000, 20000 and 40000
inside the check and records them in evidence.json.

### S-new4 — pretty printing

`Serialize` no longer emits a `RawValue`. K's `st_events` turns its wire
document into events (object or array with a count, string, unsigned
integer, boolean, null) and the adapter replays them through the
caller's serializer, so `to_string_pretty` and `to_value` lay out what K
decided. The session client checks the pretty bytes of
Bounds::DECLARED, and the differential compares
`to_string_pretty` of every accepted document between the unmodified
crate and K's events.

### S-new6 to S-new10 — accepted mutants

Each seed is a fixed row of oracle/mutations.tsv and is refused in every
check: trailing bytes after the document, a duplicate field, a
one-element copies pair, `null` for a boolean and mode 3. The inputs
are vectors 44, type 17 vector 40, type 35 vector 40, type 16 vector 40
and test_st_ignored_octet's mode 3 call.

### Generated inputs (R11) and limits (R12)

`oracle/compare.rs` runs in the check: 1,050,000 grammar documents for
each of the 15 type ids against the unmodified crate's serde derives,
comparing the canonical bytes or the refusal, the pretty bytes from K's
events, and for one document in four the positional round trip. It
panics on the first difference.

The remainder: a refusal carries no serde_json message. K returns -2
and the adapter reports `invalid Studio value for type N`, where serde
names the field, the expected type and the line and column. The row
names that remainder.

### Bypasses (R9)

After the positive run the check makes `document()` return its input,
then makes `events()` return a null event without calling K; the
session client must panic on the K projection assertion each time.

### Mutations

kmutate seed 17, 150 faults per file, on board, codec and the new events
file. Every survivor got a test (test_st_skip_strings,
test_st_skip_numbers, test_st_skip_members, test_st_sum_shapes,
test_st_events_*, test_st_ordinal_past_end) or a line in
mutation-survivors.tsv; the reruns in oracle/kmutate.tsv show the
remaining survivors are those lines. The first codec and events runs
left 24 and 6 survivors. The first board run left 3, at lines 116, 131
and 142. Its table was overwritten by the rerun, so those counts come
from the session log. The reruns leave 12 of 450 (board 0, codec 10,
events 2), each with a reason.

### Results on 3214567e

The full check passed on 2026-12-15 under compiler 3214567e (Update 7,
evidence.json) and earlier the same day under 91ed8193. On 3214567e:
104 K tests (83 Rust vectors, 21 private) in native-o3,
native-asan-ubsan and pilot, 104 in wasm32. Lean approved 771 sites
and kept 495 checks (770 and 496 on 91ed8193). All 12 fixed mutations
are refused. 15,750,000 generated documents gave no difference in
canonical bytes, refusals, pretty bytes or the positional round trip.
Ignored-value depth timings: 7,785 ns at 512, 13,474 at 1,000, 67,498
at 5,000, 267,255 at 20,000 and 589,909 at 40,000. That is linear at
about 14 ns per level on this run, against 5.8 ns on the 91ed8193 run
under different load. exact-session-api passes 1 test and
exact-studio-api has none. The client passes 3 round trips and 3
document checks. The adapter reproduces all 83 vectors. Both
bypasses are refused.


## S1 — K owns the document

The audit showed that returning the input from document() left the
previous check green. The runner no longer reads or rewrites the
reference declarations or installs remote Serde derives. The committed
adapter declares typed Rust fields and lends positional arrays to
st_transform. Variants travel as ordinals. Only K maps those positions
to field names, orders them and decides which values are accepted.
In the opposite direction K returns a positional value that the host
projects into its types. K also supplies both declared constants and
the refusal constructor. The ABI targets the session JSON transport.

The session client now checks the exact wire bytes of Bounds and the
typed result of decoding a reordered object with an extra field.
The check also compares the Rust generator's entire output on the
adapter. After the positive run it mutates the scratch adapter to
return the input from document(). The check requires the client's
specific projection assertion to panic. A compile failure cannot
satisfy this condition.

## S2 — Deep ignored values

The Rust generator builds Bounds and Refused objects with an extra
array at depths 126, 127, 128, 200 and 512. Before the fix both types
failed at the four greatest depths, including the reported depth 200.
The new K input walk validates each delimiter, using the checked
prefix to recover parents past its cache. It skips complete unknown
values during field projection. Malformed arrays at each depth still
have to fail. The vendored base snapshot is unchanged.

## S3 — Tuple arity

The generator includes a third element in a Said::Edited pair.
test_st_pair_overrun also ends the output loan after the third comma.
This distinguishes invalid tuple arity from a later capacity failure.
Changing i>=2 to i>=3 fails this test.

## Follow-up mutations

The seed 17 sample rejected all 40 board mutations and 35 of 40
codec mutations immediately. Four more failed on replay after adding
test_st_deep_prefix and test_st_missing_optional. The remaining
stack guard is unreachable in the acyclic schema. The field stack
is independent of the ignored-value scanner. The auditor's tuple
mutation failed case 73 in the expanded replay.
