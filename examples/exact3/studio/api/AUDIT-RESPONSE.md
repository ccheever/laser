# Studio audit response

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
