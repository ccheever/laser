## For the lead

No change to the shared schema. Include join.txt in order. The shared
graph already supplies base_validate, base_trunc, base_round, base_ceil,
plan_host_owned_source, CE_BAD and ce_roster. The catalogue stores a
local copy of the immutable stdlib names. cp_lookup_for returns a u32
with CpLower.tag in bits 0..7, field or payload starting at 8, column
kind starting at 24 and 0xffffffff for absence. See README for the
visitor and source protocols.

At aa1a78cb3 the unchanged join of index, catalogue, bytecode, clocks
and session passed laser check. All ten groups also checked with zero
diagnostics in scratch with these two changes to oracle/combined.py.

1. Replace the peer removal in joined() with a single provider of
   SC_NONE and sc_flag. Both sites/vendor/schema/common.lsrk and
   native/vendor/schema/common.lsrk have the same declarations. Both
   join manifests omit them now. The prior check for a duplicate in
   sites/vendor/schema/selected.lsrk raises ValueError on line 117.
2. Omit the extra provider blocks for display and links before the
   group loop. The display manifest already supplies layout and radix.
   The links manifest supplies fields and number, including base_float.
   Keep the base_whitespace fragment.

The aggregate coverage at aa1a78cb3 records five partial paths and one
complete at rung 1. Please regenerate the six rows from this group's
coverage.csv after merging. No shared type or join.txt change is needed.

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
