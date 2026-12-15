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
| collection | Lead | Envelope layout and codec |
| account | Lead | Envelope layout and collection framing |
| collection_tests | Lead | Format fixtures, collection and account |
| launch | Lead and opcode flags | Table access, instruction walk and values. Builder for integration |

The lead owns envelopes. The current schema hash is enough to start.
