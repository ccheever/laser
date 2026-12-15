## For the lead

No change to the shared schema. Include join.txt in order. The shared
graph already supplies base_validate, base_trunc, base_round, base_ceil,
plan_host_owned_source, CE_BAD and ce_roster. The catalogue stores a
local copy of the immutable stdlib names. cp_lookup_for returns a u32
with CpLower.tag in bits 0..7, field or payload starting at 8, column
kind starting at 24 and 0xffffffff for absence. See README for the
visitor and source protocols.

At 9a723f226 the joined graph of index, catalogue, bytecode, clocks
and session passed laser check. The full graph rejects SC_NONE in
sites/vendor/schema/selected.lsrk and native/vendor/join0.lsrk. The
lead can select one definition. No catalogue symbols collided.

cp_catalogue_lower_property accepts a full Field word, including border
and column payloads. cp_catalogue_key enumerates the selected support
then unread rows. Pass the previous raw index plus one to resume.
The original reference run produces 83 apps and 103 plans. The fixture
expects 81 and 101. The group gate retains the reference failure.

The schema compiler is an offline tool in generator.lsrk. The runtime
join.txt is unchanged. The standalone join also includes the base 005
JSON dependencies and generator. cp_catalogue_generate emits ordered
rows with a selector and payload. The Cargo probe compares the
recompiled names to the immutable runtime snapshot for all 128 masks.
The generator needs no new shared declaration.
