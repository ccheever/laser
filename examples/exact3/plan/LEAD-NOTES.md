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
| semantics | Lead, hash, opcode flags, page, hour cycle | Schema table access, instruction walk, value decoding and text validation |
| codec | Lead | Schema descriptors, code and semantic validation |
| builder | Lead | Typed edits, value and code construction, codec |
| format | Reader count vectors | Builder, codec and linked symbol probes |
| collection | Lead, envelope layout and field readers | Codec |
| account | Lead and envelope layout | Collection framing |
| collection_tests | Lead | Format fixtures, collection and account |
| launch | Lead and opcode flags | Table access, instruction walk and values. Builder for integration |

The lead owns envelopes. The current schema hash is enough to start.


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
The envelope writer is adopting them. Please remove the machine
specific source line from check.sh and accept RUST_TREE for the audit.

### values

PlanValuesSlot is local to the value store and can stay there.
Please update check.sh to consume RUST_TREE and the caller's tool
environment for the independent audit.

### texts

The combined checker includes base 002 text once. No new request
for a shared type landed. Verifying cutpoint checks in the larger join.
