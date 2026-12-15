# Plan texts research under LLP 0042

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Interop  
**Author:** Codex  
**Date:** 2026-12-15

## Hour cycle

[observed] Eight differential inputs and one killed mutation exercised the
extension scanner. The first run approved 13 of 25 sites. Rust and K
both borrow input and return scalars or static words with zero heap
bytes per lookup. See bench.csv for 15 alternating pairs of 250,000
lookups and a second Rust timing. The first run's medians were about
1.53 ms Rust and 1.19 ms K. Rust split and normalized the result to a
code. K returned that code directly. The difference includes the ABI
and this representation choice. No claim of integrated parity.

[inferred] Keep explicit bounds and byte scanning. No language change
is needed for this slice. The lane brief excludes other reviewers.
The Astra, Fable and Neon seats remain open.

## Strings

[observed] The 290-vector run found a dynamic needle lowering defect
even where the native, sanitized and Pilot answers agreed. See BLOCKERS.md.
An explicit bounded comparison fixed the disagreement. Nine mutations
failed tests. A borrowed PlanText stores two u32s and a flag. A fill
keeps one descriptor per resolved piece before allocating output.
Rust holds two machine words per piece. Callback replay repeats scans and
the Rust adapter copies input. Hour lookup timings cannot establish
interpolation or whole-plan performance. Retain shipping Rust.

[inferred] Prefer the library comparison while eq_at is investigated.
Binding a scalar loop limit and splitting expression parsing made the
proof obligations tractable without changing the message grammar.

## Message compilation and auditing

[observed] The next run matched 699 vectors in total with 20 rejected
mutations. Tests compare the ordered compiled representation independently
of evaluation, including literal versus numeric equality and invalid keys.
An audit keeps base sets by offset and length and reuses the entry search.
It emits the fields of PlanCatalogIssue directly into a private writer.
The compiler stores borrowed pattern spans instead of cloned strings
and exports complete variants at the boundary. Repeated key lookup is
linear in prior arms and sorting distinct names can take quadratic work.
The adapter also moves bytes for each host call. These costs remain open.

[inferred] Keep the base integer parser and a single scanner. The plain
integer record import cannot pass PlanCompiledMessage or its arena. No
new language proposal beyond the existing record-import work is needed.

## Product records

[observed] The first combined run matched 833 vectors including 134
surface cases. An additional examination of the linked executable found
the marker at byte 301355. The initial K literal omitted the first zero
but acquired one from its surroundings. Split the suffix in two and
test the scanner against its own binary. Keep the public marker for
callers deliberately declaring records. The declaration list stores
offsets rather than copying every field during parsing. Duplicate
comparison is byte-exact and a matching duplicate pops its scratch fields.
The sorted index can move many records on insertion. There is no measured
speed advantage over Rust's BTreeMap for this path.

[inferred] Avoid language changes for the record writer. A const FFI
contract would need more than a different K loop. Keep the generic
const functions in the Rust integration experiment and count the
runtime K measurements separately.
