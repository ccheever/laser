# Command group experiment for LLP 0042

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The command group owns eight paths in the CLI plan. The
assignment counts newline characters. The incoming ledger included
one extra empty segment per file. Use the assigned 2,640 lines.

[inferred] Use the Rust options test and generated argv as the primary
section workload. Measure alternating pairs of optimized runs including
ABI costs with already materialized argument storage, and a Rust repeat
as noise control. Report paired medians, uncertainty and memory. Require
a clear win on both the section and the integrated command before
adoption. A missing integration or an inconclusive interval retains Rust.

[observed] Relevant current studies are LLP 0041#parallel-handoff and
LLP 0041.004#conversions. The frozen group interface uses u32 for indices,
u64 for totals. LLP 0037#can-the-writer-describe-its-result motivates
checking output bytes and counts independently. No new syntax proposed.
The lane brief excludes reviewers and remote commands. Astra 6.3, Fable
and Neon seats remain open. All assessments here are the author's.

## Build options

[observed] The original five options tests supply the first five
vectors. Extraction appends an observer to an unchanged build module
in scratch. An initial extraction included a dangling doc comment
("this doc comment doesn't document anything"). Ending at the warning
helper's closing brace fixed the oracle. The 65 differential cases
and a short-loan and malformed-input test passed all three arms and
Wasm. A seeded million additional native comparisons accepted 101,307
and refused the remainder. The parser allocates no heap and publishes
only after validating all constraints. It borrows text.lsrk from base
007 for validation. Repeated byte ranges are less concise than the Rust
iterator but leave no stored references to argv.

[observed] [Raw samples](oracle/options/bench.txt) include 15 triples
of 130,000 calls. Rust's result occupies 104 bytes and the K caller
reserves 32 output bytes. K also needs the flat argv. Both inputs were
already packed. Rust string validity is given and K checks UTF-8.
This is a loss on the section, with no evidence of integrated parity.
Retain shipping Rust. No language change proposed.

[observed] Median paired K/Rust time was 11.16× (range 2.61–31.69×).
The Rust repeat median was 672,167 ns vs 674,292 ns for the first arm.
The first audit reported "40 seeded, 39 refused, 0 timed out, 1 SURVIVED"
for cli_arg_end with < changed to <=. A direct empty and unterminated
slice check raised the total to 67 cases and refused all 40 changes.

## Verify

[observed] The pinned contract binary invokes the harness as its Cargo
program. The harness observes cwd and argv, including repeated flags
and values identical to the selected file. A harness build initially
failed with E0283 at ExitCode::from(...parse()). The child now parses
a u8. Paths under scratch are normalized to /sdk and mycargo in the
transcript. The original command unit supplies the fallback invocation.
K replays canonicalization, marker and process requests, stderr/stdout,
signal fallback, saturation and short loans. The 73 initial replays pass
native, sanitizers, Pilot and Wasm. A separate million-case generated
run compares the verbatim Rust parsing prefix up to canonicalization.
It selects 59,324 paths. The generated arm captures output macros and
does not perform I/O.

[inferred] Replaying up to three completions avoids a retained OS handle
or interior view. It also repeats the UTF-8 scan and reparses flags.
A typed value for history would remove packing, but no language change
is indicated. K requires a 40-byte ticket buffer, up to 120 bytes of
history, an output loan and borrowed path bytes. No timing parity claimed.

[observed] The first verify mutation sample refused 37 of 40. The
unchecked boundaries were meta length, maximum errno and maximum result
length. Splitting out the length comparison allowed testing 2^32-1
without allocating 4 GiB. The next sample missed an extra separator in
the error for a trailing slash. Empty-root and slash-root regressions
and a non-Unicode display check brought the total to 76 replays and
40 of 40 refusals. Raw bytes are preserved except for display.

## TypeScript build results

[observed] The three driver payloads in build_refusals and generated
cases exercise the original decode_hex, verify_ibc_header and the
selection expression of build. K and Rust agreed on 24 fixed cases
and 1,000,000 generated arrays (214,485 accepted). Two further tests
cover short storage and sidecar order. An unchanged-copy kmutate
control timed out after 180 seconds before seeding. The same host
timed out running rustc, cargo and Laser version probes.

[inferred] Keep the base 007 codec, fields and number modules unchanged.
Reject plus explicitly before base_unhex because Rust decodes each nibble
with to_digit. The extra scan is a cost to measure. No language change
suggested. K borrows a half-input output loan and error storage. Rust
still deserializes Result<Vec<String>,Value>, chooses the executable,
selects plan sources and operates the child. The isolated publication
order helper needs producer-owned IDs at the join.
