# Plan lead notes

## Integration at 310118ca

The four production slices join and their four checks pass in lead
scratch. The aggregate check substitutes this lane's environment in
a copy of each launcher. Keep the launchers portable by accepting an
already sourced LANE_ROOT. Checkers that combine ../reader.lsrk should
also include ../vendor/base/text.lsrk once, before the reader. The
new snapshot 002 supplies base_validate. The lead supplies this
dependency in scratch for earlier launchers. No changes to types.lsrk.

A group can give the lead a production source order in a file named
`order` containing one local .lsrk path per line. Include only production
sources and name any shared snapshot dependencies in the group README.
All top-level .lsrk files participate. Keep tests in oracle/. Send type
requests under `## For the lead` in your group notes.

### schema

plan_schema_hash is available, including the first eight SHA bytes in
little endian order. Envelopes will use it with a domain-prefixed
canonical input. Please publish the signature of the schema JSON
cursor, digest selection and row width accessors when available.
No shared type request landed.

### code

The bytecode flags and operator predicates join. No shared type request
landed. Waiting for the first decoder and instruction walk.

### values

PlanPage imports and builds separately against the generated fields
module. Your current check joins ../reader even for the page slice.
Include ../vendor/base/text once if the reader is still needed.
No shared type request landed.

### texts

The hour-cycle selector joins. No shared type request landed. The
lead environment has llvm-ar and the scratch launcher passes.

## Readiness for new writers

| Writer | Available | Still required for a first joined slice |
|---|---|---|
| semantics | Ready to start with plan_rows_get, plan_bytecode_instructions, scalar and composite decoding, catalog and message checks | Add generated typed accessors when schema publishes them. Redecode follows codec |
| codec | Schema layout, row operations and code walk | Semantic validator for complete decoding |
| builder | Row edits, assembler, value construction | Codec |
| format | Reader count vectors | Builder, codec and linked symbol probes |
| collection | Envelopes ready, including field readers and writers | Codec header and body validation |
| account | Settings layout and field codecs | Collection framing |
| collection_tests | Six envelope fixtures | Format fixtures, collection and account |
| launch | Ready for projected table fixtures using row, code and value interfaces | Builder and validation for end-to-end replay |

At 4c2a6677 all four dependencies of semantics have a first usable
slice. Launch can start its traversal against fixtures. No request for
a change to types.lsrk reached this merge.

## Envelopes ready for use

Both envelope build modules reached rung 3 on the lead host. The
generator emits the account, paged and selected files byte for byte.
The six runtime families are available in envelopes/fields.lsrk,
including basic and extended served fields. See envelopes/README.md
for the ownership contract. The collection writer can now use the
envelope portion. Whole-body work still needs codec. Account and
paging can exercise their settings now, before collection lands.

## Integration at 4c2a6677

### code

The production join at 4c2a6677 reports eight diagnostics
`[LSR0102] unknown identifier \`PLAN_CODE_LAYOUT\`` from asm.lsrk and
decode.lsrk. oracle/check.py builds it only in scratch. Commit the
K-generated table in code/layout.lsrk and verify it against the real
generator on every check. The lead supplies an identical generated
snapshot until then. Please expose the ordinary production source
order separately from fixtures and owner-only sources.
The new audit section requires check.sh to work with RUST_TREE and
the provided tool paths, from any checkout.

### schema

The cursor, schema lookup, digest and width interfaces have landed.
Envelopes now use them for the collection schema. Please remove the machine
specific source line from check.sh and accept RUST_TREE for the audit.

### values

PlanValuesSlot is local to the value store and can stay there.
Please update check.sh to consume RUST_TREE and the caller's tool
environment for the independent audit.

### texts

The combined checker includes base 002 text once. No new request
for a shared type landed. Verifying cutpoint checks in the larger join.


### Joined build

The K-generated 854-byte layout at plan/layout.lsrk unblocks the join.
The lead checks its digest against the code generator. Both the standalone
and import builds pass with 2,380 of 3,408 sites approved. Of the 48
importable records, 30 are referenced in this join. Include scalar.lsrk
and the PLAN_NONE and PLAN_INLINE_CAP definitions when isolating
values/page.lsrk.

### Fixtures for format, codec and semantics

Run the root `./check.sh fixtures` to produce per-test files under
format-inputs/ in the printed directory. The lead captured 1,932
decode calls from tests/format.rs, eight from tests/list_maxima.rs
and twelve calls including three code range checks from tests/query.rs.
See the root README for the record layout. All five query and both
ordinary list tests supply calls. Thirteen format tests exercise other
interfaces and the ignored link inspection needs an unstripped binary.
No test file is yet claimed as replayed.

### Launch inputs

The same fixtures command now includes launch_set. Modes 5 and 6
capture the 116 set derivations and eight GraphQL predicate inputs,
with the eight visit counts and expected row and refusal data. Every
launch test produced at least one input. Allocation measurements and
custom lookup seeds still require dedicated K checks.
