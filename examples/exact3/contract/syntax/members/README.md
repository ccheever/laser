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
