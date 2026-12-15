# Viewport port study

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Field lookup

[observed] The unchanged Field implementation from viewport_topology.rs
and the K lookup agreed on 166 byte strings. The Rust probe adds UTF-8
validation to match the K boundary. The 2,094 borrowed input bytes
require no heap allocation during lookup on either side. The first
21 pairs in baseline.json gave a median K cost above Rust of 23.63 ns
per name (paired bootstrap 95% interval 18.56 to 26.15 ns). The time
includes generated FFI and validation for each name. The shipping Rust
call starts with a validated str. This is insufficient evidence for a
switch. Keep Rust. The shuffled order in the plan was replaced by stable
fixture order followed by seeded byte mutations to ease reproduction.

[inferred] Checked byte windows and labelled calls were enough here.
Keep the explicit length checks before eq_at. No language change proposed.
Compare once per plan in a later integrated optimization pass. No independent
reviews were run. The lane brief excludes all three reviewers.

## Retained lists

[observed] The first 30 distinct list edits from the viewport unit filter
agreed on all three builds, including hook diagnostics. The emitter shifts
the suffix in a private byte loan after each unique anchor check. It uses
one output loan instead of successive Strings. The Rust boundary still
collects plan and dependency facts. The existing field benchmark is the
lane baseline. List timing and peak memory remain unmeasured.

[inferred] Keep the ordered hooks. Combining searches would change which
duplicate is refused first. No syntax change proposed.

## First paint

[observed] The guard uses raw numeric bits, base 006 display and JSON quoting,
and the sanitize group's script escaping. The integration reader passes
comparisons and truth values from plan analysis. A WebSpan imported from
types.lsrk identifies text without a Rust reference. The first enlarged
replay passed 225 tests. The stock and differential runs both hit the
pointer_style byte ceiling in oracle/failures/stock.txt. No byte change
is justified. The field benchmark does not measure the complete guard.
String constants use an internal arena for the quoted bytes.

[inferred] Keep six-word comparison records at the scalar boundary for now.
A shared descriptor could reduce the number of offsets to audit. No
language change is needed.

## Projected rows

[observed] K emits the readers, comparisons, counter hooks, gate replay,
rollback and retirement. The scratch Cargo run passed 16 unit tests under
the viewport filter and the 292 comparison publication cases. It retains
Rust isolation of resource reads, collection of action references, and
clock and expression generation. The writer accepts a caller loan and
retries on capacity. This has no integrated timing or memory comparison.

[inferred] The sampled order differs from Field::ALL for motion and
scheme. Keep distinct order functions and the comparison against the
publisher. No compiler change proposed.
