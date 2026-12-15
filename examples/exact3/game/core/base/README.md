# Base join

Always start with `../types.lsrk`. Append the implementation before
`shared_tests.lsrk` and the domain tests. The shared declarations have no
foreign ABI. K sums at this pin are fieldless. Pair GcRefused with
GcRefusal, GcLoadError with GcLoadFailure, GcOutbound with GcEmission,
and GcInputKind with the row named by GcInputEvent.payload. Validate
both parts under the same owner before use. Inactive fields are ignored
and never included in an encoding. GcSpan is a loan into one issuing
table. Check it with gc_span_fits, then check the table's lifetime. Use
gc_checked_phase on input before publishing GcPhase.

Follow the manifest for the current Game Data prelude, text and
digest, then `chance.lsrk` and `world_chance.lsrk`. The draw functions
keep a private bounded UTF-8 loop to preserve their no-trap proofs.
The generated suite compares both validators against Rust.
gc_draw takes selector 0 for custom words, 1 for an entity packed with
its generation high, 2 for a number or 3 for a UTF-8 name. Results
include both words, the roll and status (0 success, 1 bad purpose,
2 bad name, 3 unknown selector). Internal gc_world_roll helpers accept
a GcClock, GcRollKey and validated text. Insert GcTick after the clock
for the at forms and append a u32 index for the n forms.

The [join](join) lists paths from the crate root. Assign the code
after world_chance in order to the compact save section owner.
Call `gc_section_capacity(src, decode)` to size the loan, then
`gc_section_append(src, edit store, used, decode)` with separate source
and destination storage. K allocates from the suffix starting at used.
It returns a GcBlockResult. Success gives the new total prefix length.
Raw, Invalid or Full leave length at used. Only Invalid supplies a
decode offset. Bytes at and beyond the returned length are scratch.
Release a range by returning to the earlier prefix after ending loans.
The underlying gc_lz_compress and gc_lz_decompress functions use a fresh
block at offset zero. A valid decoded length of zero is a success.
The one-byte delimiter, lengths and input count in replay files are
test framing only. They are never put on the save wire.
