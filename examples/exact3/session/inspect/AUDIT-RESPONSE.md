# Inspection audit response

The reviewer found no wrong Rust result. The four implementation rows
remain partial at rung 2. The four Rust test files remain untouched at
rung 0. Their original bodies run in the integration comparison, but
some cases never reach inspection and some need unavailable fixtures.

## 1. Losing candidate past the end

Two tests in oracle/test_trace.lsrk failed with the reviewer's wrapping
advance and passed with the original guard. One passes a complete
trace with a losing candidate that claims four file bytes and supplies
three. The other checks the reader cursor at three boundaries. A short
file stops immediately after its length. An exact fit reaches the
missing line number. The complete record succeeds. The full check also
seeds this precise guard removal and requires a named failing Wasm test.

## 2. Stale position and property results

The seven implementation sweeps now use the same joined sources and
compiler pin as the check. Each tries 40 faults with two workers. The
file's own replay runs first. Only survivors run the broader replay.
The check verifies the source, vector, harness, vendor, compiler and TSV
fingerprints and requires an explanation for each survivor.

The final sample rejected 276 of 280 faults. All four equivalents are
in development.lsrk. Two test an impossible zero index size, one returns
zero just before an empty loop, and one removes an unreachable failure
after revision validation. See mutation-survivors.tsv. A changed
compiler pin was rejected in a separate negative check.

New cases include signed zero in an unsigned position, short suggestion
buffers, a conditional link without a colon, a malformed key reader,
an unknown host with a web suffix, invalid text in the JSON and trimming
helpers, missing owner slots and a named caller with the wrong path.
The native schema check tries every smaller output size for each frozen
refusal. K replay also probes the start of two successive suggestions.

## 3. Does the CLI use the K answer?

oracle/runtime.py builds a third CLI. Only K changes. It rejects
`badge.contract:5` and changes the message when no node is selected.
The unchanged Rust test
`shared_declaration_lookup_reports_both_use_ids` must fail on the
altered address with the source-place diagnostic, and must pass on
both ordinary builds. The live fixture separately checks the changed
selection message and lookup result. A build failure cannot satisfy
the control. The test must also identify the current staged source.
The check requires a fresh compiler record and four linked K symbols.
An initial rerun had reused a focused control from Cargo's cache.
Its old path was detected and the evidence was discarded.

The 23 original-body substitutions and 23 calls that discard the K
answer are compiled and checked against reviewed caller hashes. These
are static checks. The CLI control exercises two paths at runtime.
Seven binding omissions exercise the differential executable. None
of this establishes that every CLI branch reaches K.

## 4. Generated links and defaults

oracle/vectors.rs now constructs nested Token and Omitted origins,
both Default owners, valid and invalid byte ranges, empty names,
multibyte text, whitespace and conditional names. For each generated
trace the harness compares both inline and paged K output to the
pinned Rust renderer, including the exact refusal. The generator
records counts in evidence.json under rung2.trace_detail. The
reference check rejects a run missing any of these categories.

## 5. Reproduction and limits

The text adapter uses K references and 64 KiB transfers for trace
payloads, selected labels, descriptions, lookup fields, checkpoint
text and diagnostic subjects. K orders the trace fields and chooses
link spans before further reads. It escapes lookup IDs and indents
JSON across pages. Failed JSON pages leave the cursor unchanged.
Binding errors from the text writer return a diagnostic instead of
triggering the former assertion or trap expectation.

The fixed probes include multi-page Unicode, NULs and strings resembling
references. Generated checks also force seven-byte pages. The supplementary
repro/limits.rs probe checks 4,294,967,298 bytes of one JSON string
across 65,538 pages and verifies an injected BoundsTrap diagnostic.
It consumes the output as it goes, so the whole final allocation is
untested. A single metadata plan, structural counts, parser inputs and
the binary development table still have u32 ABI limits. Rust owns final storage, resident
values, file access and serde conversions as detailed in coverage.csv.

Standalone Lean verification approved 1,778 sites with 858 residual
on each target. The 212 cases passed all three Laser arms and Wasm
in a clean archive without the Rust tree. A separate default-fuel run
also passed. The ten-group run with refreshed dependencies passed
the same cases. The ordinary joined build stops at a stale provider.
After staging refreshed sources, the 17-group assembly still has
incompatible host-edit and root-scan interfaces. The exact diagnostics
are in joined.json. The scope and substitutions are in NOTES.md.

The final full check exited 0. All 11 stock and linked comparisons
matched on counts and failing test names. Each package run exited
101 with 427 passed, 16 failed and 76 ignored. The assigned suites
accounted for 52 passes and eight failures. Both dependent runs
passed 14 tests and both same-length source edits passed. The ordinary
CLIs agreed on 16 live operations. The perturbed executable failed
exactly the intended test at line 292 of the current overlay. See
evidence.json for the negative control, failing test names, diagnostics
and command history.

## 6. Toolchain and instructions

The Wasm linker is present here. The check builds and runs Wasm via
Node and checks all three Laser test arms and their entry statuses.
The seven base files compare byte for byte with snapshot 007. The
check takes its tools and trees from the environment. Generated K and
frozen inputs are committed.
