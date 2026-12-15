# Drawing audit response

The [seven rows](coverage.csv) stay at rung 2. Three sources are
partial and four test or fixture files are replayed. The changes address
the audit of ac4d811f0. The independent recheck belongs to the coordinator.

## F1. Obsolete arguments

The Rust oracle calls Drawings::read on a checked call to d(1). The
manifest includes the reported row with wasm a.wasm, args [] and one
page. It also covers null args and a missing wasm key. The resolver
panics if the reference proceeds past admission. Three request vectors
compare the error bytes, including the 77-byte refusal. A private test
passes the typed fields through web_draw_manifest and web_draw_file
and checks that no resolve is requested and no credit is spent. The
targeted M7 edit removes the step-one guard.

## F2. Drawer ABI

The [Rust module cases](oracle/module_cases.rs) now exercise wrapping
addition of −1 and 9 with eight data bytes and heaps 8 and 16, wrapping
multiplication and subtraction, explicit memory zero with data ending
at 12, and nonliteral heap initializers using addition or global.get.
M6, M8 and M12 target these decisions. The checked-add edit traps on two
vectors. Heap 12 targets the alignment edit M13. M14 makes no difference
on a well-formed memory with no maximum. A private framing test supplies
an extra limit after flag zero so the reader must reject it directly.
The strict module generator now uses eight templates. General instruction
validation still runs in Rust and can change which error comes first.

## F3. Containment

The host resolves the path and frames the encoded bytes of each app and
file component. web_draw_path checks for a prefix of whole frames and
supplies the containment bit to the file job. Nine Rust strip_prefix
cases include equal paths, a shorter file path and a sibling with a
shared string prefix. The trace requires web_draw_path. The host still
provides components, constructs the provenance key, performs reads and
checks read capacity. See the [interface](README.md) for other host work.

## F4. Linked comparison and reproducibility

verify_trace requires the stock control and failure summaries for failed
web targets. Both the main check and the retry recorder require
`only_linked == []`. Adding an extra_case_failure to a scratch copy of
a failure log triggered the assertion. This comparison does not permit
any failing suite to pass. The focused run also skips each observed K
entry independently and requires an actual failing Rust test with the
skip marker. The binding digest omits the generated comment header with
the checkout revision and build path. Two different build directories
gave the same SHA-256 over all Rust attributes and bodies.

## F5. Malformed signatures

The new vectors first reproduced the discrepancies. The K reader now
matches Rust on the nine added signatures through both Layout::verify
and module::check. They cover versions −1 and 2^32, the stray 0 after
Number, string and map variants, lone high and low surrogates, an unknown
scalar and the previous nested short record. This fixes specific cases.

**The serde_json diagnostic texts for malformed signatures differ.**
The coverage notes, lane blocker and [failing example](repro/README.md)
now describe that wider limit. The reviewer's generator found 38,122
text differences. The separate one-million-input stream in oracle/bulk.rs
found 32,835 text differences and no decision differences. These are
different samples. The full check records the first disagreement and
counts the mismatches as a failure. The strict generated comparisons
remain separate.

## F6. Site width and frame bounds

The old site type failed to compile the new large-site vector calls.
Both scope and children now take u64. The adapter passes the entire site,
and Node uses BigInt. Rust formatting supplies expected bytes at 2^32−1,
2^32 and u64::MAX. File and frame lengths remain u32. A larger file is
refused and wire::count can panic on a larger count. The simulated large
read remains a failing check until publication can handle chunks.

## Recheck

On compiler 91ed8193, the committed 583 vectors and 21 private tests
passed on all three arms with RUST_TREE unset. The full check regenerated
the vectors from the locked Rust tree, compared their bytes and passed
the same tests. It rejected 23 targeted mutations including M6, M7, M8,
M12, M13 and M14. The [kmutate sample](mutation-results.tsv) refused all
44 edits across the 14 implementation files. The preliminary sample
accepted four changes. The [history](oracle/mutation-history.tsv) names
the new tests for unrelated numeric manifest keys, invalid tags and
lexer error priority and return value. No sampled mutation remains
unexplained. The sample does not exhaust possible edits.

The linked run passed 21 focused Rust cases and seven dependent tests.
Each of 19 skip trials failed as required. See [the report](REPORT.md)
for full-suite results and [evidence](evidence.json) for the commands,
counts, compiler and Rust pins, binding digest and comparisons.
