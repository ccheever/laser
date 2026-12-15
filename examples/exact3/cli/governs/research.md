# Port notes

The scan corpus combines all eight strings in the three inline tests, eight
boundary strings and 32 LCG cases. The three Laser arms match the ordered
triples. K validates UTF-8 and writes offsets. Caller projection materializes
owned strings if required. The paired scan workload compares complete offset
arrays after each call. See oracle/bench.json for six pairs and process RSS
in KiB. Rust constructs its public Vec of owned strings first. K avoids
those allocations. This cost difference and the coarse RSS resolution mean
the measurements cannot establish parity for the integrated tool.

The diagnostic pool and UTF-8 helpers come unchanged from the local diag
experiment. Base snapshot 001 supplies text and vectors. cli/op has an
interface only. No compiler edits or independent reviews.

## Records

Twelve parser cases and fourteen pattern pairs compare complete record
trees and path predicates. Seven edits detected bad parsing or selection.
K allocates sibling-linked nodes in caller loans, including the lines needed
for precise problems. Whole input lines remain live for later validation.
This costs memory on prose-heavy documents. The serializer extends the
vendored visitor for boolean fields. The host request path needs integration.

## Host protocol

The adapter ran fourteen inline tests including git fallback and unreadable
copy files. K suspends in a node with a phase and resumes with the operation
code and bytes. Host loans are zeroed virtual allocations. The first
compiler update permits integer field declarations in another file. It
does not remove the join here because DgState and DgWriter are edited
across helpers. The TOML extension adds dotted and quoted paths but has
incomplete scalar and syntax-error coverage.

## Answers

Selection uses a stable numeric rank, decision and check tables use
linear lookup. Citation text never accumulates across file completions.
The vendored unknown-number test passes over K. The Rust projections
materialize public fields and use static enum strings. K keeps a private
checkpoint for queries against the same record.

## Discovery

The two discovery unit cases pass against the K lexer and module driver.
Pending module reads keep explicit continuations for their lexical order.
The lexer treats non-ASCII non-whitespace bytes as identifier material.
This overaccepts Unicode punctuation. Automatic target checks currently
assume regular files and directories.

## Resolution

The first repository run exposed rejected decimal timing fields and a
64 MiB pool limit. The K table parser now accepts decimal array elements.
A 256 MiB byte loan fits the target cache in this workload. Audit the
allocation before adoption. The adapter ran the original 18 pieces cases
successfully and the four record cases with the same three stock failures.
The Rust Workspace projection borrows a path from the published package
map. K parses flags, resolves the packages and decides whether tests run.

## Rendering and operation

The K adapter runs 20 unit cases and all five exact-cli render cases,
including the tenfold fixture. The dependent fixture suite reports one
unrelated push.evolution-refused wording mismatch. It reports no governs
mismatch. K constructs both the machine result and findings, including
the diagnostic fixes. The local op projection supplies null on refusal.
The adapter only converts the result fields to the Exact3 ABI. A fresh
Wasm32 library build succeeded. Execution comparison is pending.
