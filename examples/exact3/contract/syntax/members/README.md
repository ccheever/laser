# Contract syntax members

This group owns the nine modules below. Join the base snapshot, shared schema,
lex and this directory's sources in the order specified by [PLAN](../PLAN.md).
The [shared declarations](../shared.lsrk) give the full public field and variant
mapping in Rust declaration order, including the 47 Step variants. Each type
in the table uses the same fields as its Rust counterpart (default becomes
default_). Variants use the same names, with their payloads stored in CsRow
cells. The table specifies the target interface. See coverage.csv for progress.

| Rust module and public surface | K counterpart | State owner |
|---|---|---|
| anatomy · Anatomy, PartDecl, Mark | CsAnatomy, CsPartDecl, CsMark (13–15) | Document |
| Anatomy::is_empty, PART, SECTION, declared, written | cs_anatomy_is_empty, CS_PART, CS_SECTION, cs_anatomy_declared, cs_anatomy_written | Reader and diagnostic writer |
| take_marks | cs_take_marks | View editor stages retained attribute IDs and marks in view order |
| members · MembersLine, Splice, Members, Deferred | CsMembersLine, CsSplice, CsMembers, CsDeferred (132–135) | Document |
| Splice::after, declared, splice | cs_splice_after, cs_members_declared, cs_splice | Component editor publishes all eight lists together |
| midi · MidiStep | CsMidiStep (136) | Document, including byte ranges |
| params · Params, ComponentParam, ParamAttr, ParamValue | CsParams, CsComponentParam, CsParamAttr, CsParamValue (141–144) | Document |
| ATTRIBUTES, ComponentParam::attr, ParamValue::text | CS_ATTRIBUTES, cs_param_attr, cs_param_text | Borrowed result ID or writer |
| sequence · Sequence, Sequence::option | CsSequence (156), cs_sequence_option | Document and borrowed result ID |
| tap · TapForm | CsTapForm (157) | Document |
| test_steps · StateComparison, FetchFailure, CallFailure, TestDecl, LayoutOperand, Step | CsStateComparison, CsFetchFailure, CsCallFailure, CsTestDecl, CsLayoutOperand, CsStep (158–163) | Document |
| FetchFailure and CallFailure · WORDS, word, named | CS_FETCH_WORDS, CS_CALL_WORDS, cs_failure_word, cs_failure_named | Immutable vocabulary and writer |
| Step::KINDS, kind, failure_line | CS_STEP_KINDS, cs_step_kind, cs_failure_line | Immutable vocabulary and writer |
| tool · Consequence, Tool, Consequence::word, Tool::derive | CsConsequence, CsTool (164–165), cs_consequence_word, cs_tool_derive | Document and writer |
| idioms · NOW_REFUSED, METHODS, is_method, method_form, argument, method_fix, refusal | CS_NOW_REFUSED, CS_METHODS, cs_is_method, cs_method_form, cs_argument, cs_method_fix, cs_refusal | Immutable vocabulary, local spelling scratch and diagnostic writer |

The document owns all referenced spans, expressions, strings and ordered
ranges. cs_member_put reserves and writes a packed row and its cells on
disjoint loans. Its caller supplies previously checked handles and publishes
only completed rows. Record defaults use empty lists, absent options and
zero counts. Copies of IDs borrow the same generation. Equality of referenced
objects is by their contents. Drop the whole generation after the final reader.

A writer returns the UTF-8 length on success. CS_NONE discards the entire
unpublished output, including any prefix written before refusal. A trap
discards the attempt with unknown charge. Retry with fresh logical lengths.
No loan escapes. Rust retains the input AST and translates IDs for tests.
The parser, tree builder, general walk and downstream passes belong to
other groups. These nine files have no inline Rust test suites.

Run `./check.sh build` for K alone, `./check.sh` with RUST_TREE pointing at
the pinned checkout for the differential and integrated checks, and
`./check.sh bench` for paired release samples. Use LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR and CARGO_TARGET_DIR from the port environment.

Three supporting exports are used by the adapter. cs_mem_window
plans a bounded loan from a u64 total, offset and expansion factor.
cs_argument_overflows selects the checked profile's panic before
writing. cs_failure_fragment escapes one scalar-aligned text page.
The public operation and data row mapping above is unchanged.

## Joining and checking

[Call conventions](NOTES.md) cover the row cursor, mark projection, list
cuts and writers. The lead's join uses the four base files matching snapshot 007
and shared declarations. Never retain a handle across a document reset.
This group implements the operations on member payloads. Grammar parsing,
scope, general AST equality, traversal outside mark extraction and final
tree publication remain with their respective groups.

The shared ABI uses u32 for slice lengths and document indices.
cs_argument takes a u64 diagnostic ordinal. It never indexes a loan.
The check compares all vendored base files against the newest snapshot.
Text inputs come from the validated document or cross an explicit UTF-8 check.
Vocabulary queries only match exact UTF-8 entries. Mark extraction
stages a retention mask alongside its marks. Only the editor commits
them. The document retains the original attribute and node spans.
Splice never mutates a source list. Caller-provided output and scratch
are disjoint. Refusal invalidates the staged generation. The input
generation remains usable for retry. No host effect needs cancellation.

The harness narrows workspace membership to syntax and validate, retains
the original package sources, test files and corpus, and compares each
locked package's identity and checksum with RUST_TREE/Cargo.lock. Cargo
builds and tests run offline and locked. The production build uses no
Rust source. The Rust toolchain is selected by RUSTUP_TOOLCHAIN. Supply
K_PIN and EXACT3_PIN for evidence when running outside the port environment.
The first output line gives the run directory under CARGO_TARGET_DIR.
The check writes evidence.json, mutations.tsv, sweep.json, the candidate vector archive
and logs there. Committed evidence is a snapshot of a successful run.
Cargo supplies the actual library paths through its JSON build messages.

The unmodified release crate supplies the text and editor answers.
A separate scratch copy records calls while running the existing tests.
The compressed [vectors](oracle/vectors.tsv.gz) include deduplicated
projections, Rust boundary examples, seeded misspellings and one
synthetic layout case for every Rust record or variant. The schema
reader only builds test data and the Rust adapter. No generated Rust
data enters the K build. The adapter replaces all handwritten bodies
in scope, borrows Rust AST values as handles and decodes K output
back into the required Rust shapes. The Rust types, their derived traits
and the rest of the parser stay available to the unchanged tests.
Static references use the K constants. Runtime queries call K before
interning the returned bytes in that vocabulary. Both drivers construct
all 91 payload shapes. The adapter round-trips each through K and checks
equality. Both call Step::kind on each of the 47 concrete steps.

Lengths and counts cross the adapter through checked conversions.
A bad splice cut returns false in K. The Rust adapter publishes the
completed lists before panicking to match Rust after a caught panic.
The checked arithmetic profile and release wrapping are compared
separately at the largest argument ordinal. The public text tests
cover 64 KiB page boundaries and 1 MiB fields. The stream check compares
each page of a logical field larger than 4 GiB. Single-document IDs
and structural slice lengths remain u32. See the [third audit
response](AUDIT-RESPONSE.md) for the distinction and tests.

The check compares the release driver with a second build using the
adapter. Both collect successful K calls through an instrumented copy
of the generated Rust bindings. The stock Rust control must omit every
required call. The adapted run must exercise each entry, each failure
family, every concrete step kind and every payload shape. A second
call per probe changes a successful K result in the test binding and
requires a changed public answer or rejection of a corrupt handle or
row. A successful call followed by the ordinary Rust answer fails the
probe. See [the result checks](AUDIT-RESPONSE.md) for the controls.

oracle/generated.rs runs a seeded differential against the original
release library for each text input operation. It reports the first
mismatch with the input and generator state.

No floating-point operation here produces a NaN result to compare.
ParamValue::text compares the displayed NaN spelling. Row storage preserves
opaque input bits, including NaN payloads and both zero signs. Only the
number writer folds negative zero, matching Rust's integer formatting.

The default check runs 51 targeted mutations. It verifies the recorded
kmutate results and resamples modules when the compiler, joined K, vendor,
cases, vectors, sweep inputs or recorded results differ. Run
`./check.sh sweep` for a fresh sweep ignoring all records.
The sweep includes each module's own cases and reachable
definitions, including every view batch for the editor. The full
replay includes all views. See [evidence](evidence.json) for actual counts.

## Scaffolding

The seven production K files total 573 lines. The private tests occupy
593 lines. The oracle directory contains 2,467 lines of harness source
outside adapter/, including the benchmark, replay and audit scripts.
The adapter is 808 source lines including the projection generator and
its runner. check.sh has 59 lines. These counts exclude Cargo.lock,
generated bindings, scratch output, vectors and logs. None of the
scaffolding contributes to port coverage.
