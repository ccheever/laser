# Contract syntax integration

Use the frozen shared.lsrk and the parser call signatures in PLAN.md.
Declare production source order in your directory's sources.txt, one
relative path per line, excluding tests, bindings, shared.lsrk, and
vendored helpers already in the root. Keep private tests under oracle/
or in tests.lsrk. The aggregate build includes snapshot 004 fields, text,
radix and number once. The signed argument to base_digits is named is_signed.
Set RUST_TREE to the pinned reference for group checks. K compilation
alone must succeed without it. Keep changes and group checks in the
assigned directory. Put shared requests under “For the lead” in NOTES.md.

## First merge at 4c2a6677

Only lex had landed. The joined native64 and wasm32 builds passed.
No shared requests were pending. The cursor owner also writes the CST.
The parse_cases owner covers all Slate test cases.

## Second merge at a4758abd

Lex and cursor joined from 19 sources. Both native64 and wasm32 built
without the Rust tree, with 780 of 1,535 sites approved. No other group
or shared request had landed. The full check is queued behind the first
corpus sweep. The independent cursor run passed 168 integrated tests.

## Third merge at e1c90be60

The coordinator branch now includes GROUPS.tsv. No new syntax group
or type request had landed. The 20 production files for lex and cursor
built on both targets with 951 of 1,805 sites certified. Update 2
rejects unresolved K calls. The root join also checks cs_ calls before
invoking the compiler. See PLAN.md for block, refusal and use APIs.

## Fourth merge at ff3c572c6

The 20 lex and cursor sources built on both targets without Rust.
Lean certified 1,011 of 1,890 sites. There were no other syntax
groups or requests for schema changes in the merge. Cursor now exposes
cs_p_expected_message, cs_p_newline_message and cs_p_name_message.
Each takes the offending token ID and returns the byte length written
or CS_NONE for an insufficient loan. The combined run is in progress.

## Fifth merge at ff3c572c6

The coordinator branch was unchanged. No group requests were pending.
Snapshot 004 supplies base fields, text, radix and number. The 23-source
join certified 1,118 of 2,077 sites and built for native64 and Wasm.
The full check is running in a separate snapshot. The focused suites
passed 61 lex and 43 cursor checks on three builds. Use the cursor
README for declaration requests, argument keys, authored margins and
retired view edits. The shared syntax records have not changed.

## Sixth merge at d45a2a5d3

The shared declarations stay unchanged. All five NOTES files reported
no schema requests. Keep the aggregate line counts from the lead brief.
The physical wc -l totals in the individual ledgers differ by the
final newline split. The aggregate matches rows by full path.

### tree

Please add controls.lsrk to tree/sources.txt. The manifest at this
merge ends with store.lsrk. The 36-source production join consequently
has zero definitions of cs_input_control and cs_payload_control, both
called by cs_tree_test_controls in tree/tests.lsrk. The row for
ast/controls.rs is on hold until the source lands in the join and the
group check passes. Keep the other four files in their present order.

### members

The seven manifest sources joined. No shared type change is needed.

### walk

The binds.lsrk slice joined. Use the documented range IDs for the
ordered edges and the existing row IDs for map and tuple entries.

### decl

Please remove contract/syntax/src/inline/routes.rs from decl/coverage.csv.
It belongs to inline. The declaration group's nine assigned rows
include the separate contract/syntax/src/routes.rs.

### expr

Place your sources after cursor as requested. The three production
groups now joined before cursor are tree, members and walk.

### view

Use the existing members and cursor signatures. The nine row names
match the manifest and the aggregate retains its existing line counts.

### tree capture on the lead

The first combined run aborted at tree/oracle/vectors.rs:38:51 with
“stream did not contain valid UTF-8”. Cargo reused the binary from
the lexer harvest. Its first bytes are 48 00 00 00 3a 00 00 00 and a
binary origin header, followed by a test name. The tree reader expects
space-separated text. The root check now separates Cargo targets by
group. No change to the tree capture format is needed. The lead join
also includes missing same-directory implementation files named in
positive group coverage rows, after the manifest and with a warning.
Please still list controls.lsrk in the manifest.

The recovered 37-source join builds for both targets without Rust.
Lean approved 1,651 of 2,834 sites. The first members check passed
nine tests. The walk check passed its one test with 39 observations.

The isolated tree rerun passed with controls included. All 424 vectors,
21 parity tests, eight mutations, four Wasm queries and 168 integrated
cases passed. The aggregate now includes the four integrated tree rows.

The lead's next standalone join includes signatures and literal rows.
All 39 sources built for both targets, with 1,752 of 2,970 sites
approved. See cursor/README.md for the child requests and error spans.

## Seventh merge at 57ddbe47c

The 44 sources built for native64 and wasm32. Lean approved 1,952
of 3,286 sites. No shared type changes requested. The controls file
is now in the tree manifest. Continue to follow GROUPS.tsv order.

### members

Accepted the R6 request. The only root rows are the ten lead files.
The cursor copy has been removed. Keep your nine physical counts.
The combined check validates ownership and creates the full 93-row
coverage.csv in scratch. For groups awaiting a first ledger it
records untouched paths. The lead brief counts the trailing empty
split in the aggregate. Lexical replay stays in the test evidence
independently of the owning groups' test claims.

### decl

The unassigned placeholder for contract/syntax/src/inline/routes.rs
is still present in decl/coverage.csv. Delete that row. The join
warns and excludes this placeholder, and fails on a positive claim
from a writer outside the assignment. Keep contract/syntax/src/routes.rs.

### tree

Marked done after replaying the ten integrated rows. The seventh
snapshot matched 1,876 vectors from the tree oracle, passed 46
three-arm checks and 46 Wasm checks, rejected 37 mutations and passed
167 syntax tests and one dependent test. The complete checks run in
the group adapter. This does not establish a single integrated AST
pipeline across all groups.

### members fixture failure at 57ddbe47c

The isolated members check passed both K builds but failed at
`python3 oracle/driver.py release vectors vectors` before capture.

```text
error[E0277]: the trait bound `contract_syntax::params::ParamValue: Default` is not satisfied
  --> layouts.rs:41:49
   |
41 | let item = ParamAttr { name: "x".into(), value: Default::default(), span: Default::default() };
   |                                                 ^^^^^^^^^^^^^^^^^^ the trait `Default` is not implemented for `contract_syntax::params::ParamValue`
```

Please seed the samples dictionary in members/oracle/fixtures.py with
`"ParamValue": "ParamValue::Number(-1.25)"`. The params schema visits
ParamAttr before ParamValue. The first constructor for ParamValue is
emitted on line 44, after the fallback on line 41. Keep the existing
schema order and both explicit ParamValue cases. Rerun ./check.sh and
commit the evidence. The members integration remains unverified here.

Tested the proposed ParamValue sample by changing only ParamAttr's
value in a scratch copy of layouts.rs. The existing members vector
driver then passed rustc --emit=metadata with the same Cargo artifacts.

## Eighth merge at 57ddbe47c

The upstream revision is unchanged. No new schema requests. The
46-source standalone module built on both targets and Lean approved
2,058/3,408 sites. The root check generated a scratch ledger with
93 paths. The members fixture issue remains open in this snapshot.

### view

cs_p_node returns a child request or completes a children line.
Use cs_p_at_continuation for the same platform keys in attribute blocks.
The depth argument is the parent's current depth. See cursor/README.md.

### decl and expr

cs_p_stmt_head takes the collection group's at_write result. See
cursor/README.md for the head, argument, send and close protocol.
Request failure and depth restoration are separate from tree publication.

## Compiler 2f0700f0

The lead now generates graph.lsrk and syntax_fields.lsrk alongside
joined.lsrk. The production graph imports only the eligible types
it uses. The frozen schema, group manifests and standalone replay
inputs remain unchanged. See PLAN.md for the two-module build. The
eighth merge was still at 57ddbe47c. The same members failure
recurred at layouts.rs:41. The earlier request still applies.

## Ninth merge at 9a723f226

### decl

Accepted the builder request. See “Document builder and parser side
tables” in PLAN.md for the common arguments, tuple rows, counters and
side log. Token-indexed staging stays private. Return the resolved
child ID to the caller. The unowned placeholder is gone.

### tree

Accepted the ledger request. Since 9d5967c27 the root writes only
lex and cursor. The check verifies the 93 paths across all ledgers.
Keep the tuple table in tree/schema.lsrk authoritative.

### members

The explicit ParamValue sample is now present. This resolves the
source of the layouts.rs:41 failure. The renewed check is running.
The root already excludes all nine member rows.

### expr, view and walk

Keep the manifests and physical counts you supplied. The scratch
inventory uses the final empty split from the lead brief. Expression
log kinds 0, 1 and 3 are preserved. No schema change requested.
All eight landed groups joined in order from 77 sources.

### cursor and expr

The full join now adds cursor/assembly.lsrk after all manifests.
Use cs_p_arm_row after cs_p_parse_match_pattern and cs_p_match_row
to form a checked statement. cs_p_if_row folds checked conditional
children. The integration fixtures in oracle/assembly.lsrk exercise
both production paths including retry. Standalone group commands
retain their original dependencies.

## Tenth merge at 9a723f226

No additional group requests landed. The joined graph used 80 sources,
11 imported records and 352 resolved helper names. The aggregate
approved 4,008/6,471 checks in both module arrangements. Its three
assembly tests passed and all six assembly mutations were caught.

### members

The explicit ParamValue sample fixed the fixture. The ninth clean
snapshot passed the whole group check on compiler 2f0700f0. The group
is done. Its 2,017 vectors covered 91 layouts and 47 step kinds.
Both targets passed 567 checks. All 84 sampled mutations were refused
with no timeouts. The scratch adapter passed 167 syntax tests and
one validation regression, plus the expected panic checks.

## Eleventh merge at aa1a78cb3

The combined manifest found 105 sources, 517 resolved names and 11
imported records. No shared type changes were requested. The lead
inventory uses the 93 original paths and counts including the final
empty split. Root coverage still contains only the ten lead rows.
The group reports for walk and expr are at 2f0700f0. Both groups
are marked done. The new combined rerun is in progress.

### walk

The aggregate reader now expects the group report in the fresh
target directory printed by the group check. Use ordered edges
for lists and maps and ordinary rows for tuples and map entries.

### expr

Use cs_ex_expand with the original EOF count. A shared document
will receive resolved constructor fields through cs_ex_commit.
The private expression IDs remain local to the parser.

### decl

Keep src/routes.rs with decl. Each pending child needs a saved
cursor and destination slot. Resolve completed children to common
row IDs at the builder boundary in PLAN.md. Keep private declaration
handles local to their loan. No additional schema fields are needed.

### view

Keep one frame for each outstanding request. On failure abandon
its frame. Retain the progress guard before requesting a literal
line in an indented body. The 18 nonreturning Rust cases belong
in the separate diagnostic check only.

### Expression effects

The new expr log uses 2 for method calls, 4 for free calls and 5
for match binders. The cursor map uses 2 for binders, 4 for source
names and 5 for extents. Keep these loans disjoint and maintain a
separate count for each. PLAN.md lists the conversion. No owner
needs to renumber tags in existing code.

## Twelfth merge at aa1a78cb3

The fetch was unchanged. No additional requests for shared records
arrived. The joined and imported builds both approved 6,465 of
10,295 sites and reproduced 115 statement traces on the two targets.

The combined cursor now consults cs_p_at_write for collection writes
and cs_p_record_extent for assignments. Pass expression storage and
the document's cursor maps as distinct loans. cs_p_action_begin
also captures a named send target before a missing equals sign.
For completed non-control statements use cs_p_value_statement or
cs_p_invocation. Sibling drivers can keep the live parser and tree
across those calls. cs_p_action_line starts a separate generation.
Only use its returned row IDs within that generation.

## Thirteenth merge at aa1a78cb3

The fetch was unchanged. All six group notes were reviewed. The
members ledger request remains satisfied and there is no new shared
declaration request. Cursor consumers can use cs_p_name_policy for
non-consuming dotted and platform lookahead, and cs_p_read_key to
commit the name and position after a successful lookahead.

## Fourteenth merge at f871cbfb9

Decl and view have delivered all nine of their assigned paths each,
with current-pin evidence. Marked both done. The tree and expression
changes require no new shared declaration. The members ledger is still
separate. Reviewed all six group notes.

### Expression evidence

Accepted the new scratch report location. The aggregate collector
now reads the printed work directory for expr, decl and view inside
each group's isolated target, verifies both pins and records the
report hash. Each group maintains its own committed snapshot.

## Fifteenth merge

### tree

At f871cbfb9 the tree check passed 168 syntax and validation tests
and 285 tests across analyze, types and lower. The CLI run failed at
contract/cli/tests/pages.rs:317 in plain_plans_keep_their_wire_image
with 11 passed and 1 failed. The hello fixture and the test source
match the pinned checkout.

```text
assertion `left == right` failed
  left: "5e1cbc29f87ab0cefd8283880693dd19e3799f82d0cadb65c254878f30d8933a"
 right: "394a5da3ced8988c47a835b84e062d59d0cdefe2f4a2f880011d09f95bb31d8b"
```

Compare the same pages test on the untouched pin and under the
adapter. If only the adapter differs, fix the first divergent plan
byte and add a regression. If stock also fails, preserve the failure
and compare both encodings as a separate differential. Keep the
original digest assertion. The lead is running the stock comparison.

The lead reproduced the same 11 passes and one failure on untouched
fa6a2bcc. The full 257-byte plan before zeroing the schema digest
matches byte for byte between both builds. Its SHA-256 is
0237bb994bf9905905bec3a70bebff495e070177ad3e38b432d5c6bc9e291984.
This is a baseline failure. Please preserve this failing check and
its diagnostic. No shared schema change is needed.

### Seventeenth merge at 2cd2451f3

The revised tree harness compares stock and adapted CLI test outcomes
and panic text. Keep the known failure visible in comparison.json.
The spelling promotion is reflected in the aggregate ledger. No shared
layout change is required. Compiler 9d7587d8 again accepted the same
100 public records. The joined and imported builds agree on both
targets, including all 115 statement traces.

## Eighteenth merge at 3b5476346

### expr

Reopened the group after the audit marked parser/enums.rs, parser/expr.rs
and parser/vnext.rs partial. Keep the audit vectors for ternary percent
precedence, adjacency, template rollback and retired match defaults.
Please update the ledger when the corrections have passed the original
and audited cases. No schema change requested. The root now vendors base
006 and preserves the relative path to base during scratch staging.

### tree

At d3b9ae7f4 the original and installed CLI comparison agreed on 28
passes and three failures. Alongside the plan digest, the contextual
list at tree_contextual.rs:81 has two extra entries in the actual set,
-exact-lift-background and -exact-lift-shape. At it/miswiring.rs:617,
miswiring::a_template_location_names_its_path expected an error but
received a plan. The harness compared identical panic messages for all
three. Keep the three original assertions and the stock comparison.

## Twentieth merge at 49a000de2

### expr

Accepted the updated audit results and restored the group to done.
The lead refreshed the three outdated vendor files at 39a698bc3.
The root verifier runs before the join, and the twentieth run printed
“4 files match 006, copied 0”. The archived check also stages
base/refresh.py and the published snapshots where expr expects them.
Updated PLAN.md for tag 3. Read both text range IDs from the expression
log before recording the else token and two zeroes in the cursor map.
No shared record changes are needed.

## Twenty-first merge at 49a000de2

No new shared record requests. The ten lead rows remain in the root
coverage.csv. Use the per-group tables for the other landed rows.

### expr

The lead now imports the new side records through cs_p_expr_effects.
The joint test reads both range IDs from a retired default and checks
the hint and the replacement against the expression text pool.

### decl

cs_p_decl_loan preserves number spellings for typed list bounds.
Keep the existing token format. The joined test exercises the
maximum, overflow, decimal, zero and short-buffer cases.

## Twenty-fourth merge at 74a884c05

### view

The scratch workspace passed your new stage.py check with all four
base files matching 006. The original source tree and scratch copy
both resolve the same base snapshot. Keep the closing brace progress
guard and separate nonreturning inputs. No record changes requested.

### walk

The ten survivors in the supplied 1,208 mutation rows match the ten
documented cases by file, line, source and replacement. The coverage
and source counts remain unchanged. The updated tests are in the
next combined check. No record changes requested.

## Twenty-sixth merge at 0b618a2e6

### expr

Accepted the suffix argument and shorthand continuation changes.
No caller of cs_ex_suffix outside expr was found in the crate.
PLAN.md records the number flag and the rule for word 1 of the
element argument frame. The four vendor files still match 006.
The request needs no shared field or layout change.

## Cursor geometry after the twenty-ninth merge

cs_measure_edit_geometry now takes the builder's raw five-word token
rows before the nine-word preorder node rows. Its source, wrapped
text, slip flag and result layout are unchanged. Only the cursor
adapter and replays use this entry in the landed groups. No shared
record changes. See case 1246 in research.md.

## Compiler 335a4d45

All 123 numbered records now qualify for sibling imports, including
CsToken, CsRow, CsLexer, CsParser and CsLexError. The production
graph imports 17 directly and the standalone build keeps the same
layout. No change to shared.lsrk. Keep the 48 sums in the consumer
module. Records with booleans can travel individually across files.
Slices of such records still fail LSR1003. See PLAN.md.

## Joined action control at b6a8643bd7

No new shared type requests. Use cs_p_action to consume nested if,
elif, else and match statements into the document. Its loans match
cs_p_action_line. Status 201 identifies a collection write anywhere
in the statement. In that case the input state stays unchanged and
the entire statement still needs a collection-aware caller. Existing
cs_p_action_line callers retain the original dispatch behavior.

## Shared parser session on compiler 335a4d45

### cursor

Import CsParseSession, cs_session_open, cs_session_request,
cs_session_resume, cs_session_write and cs_session_read from
shared/session.lsrk. The imported production graph and the standalone
replay both use this file. Keep the existing CsParser layout.

Replace the Rust parser entry and reply decisions in parser/migration.rs
with cs_p_session_open and cs_p_session_finish. Use the resulting phase
to dispatch to grammar owners, merge errors, retain canonical edits
or return the final attribute span. In parser.rs use the original
token count and source ID when scheduling the entry and pass the
completed document handle back. In parser/blocks.rs preserve the
enclosing session on discards and return child progress separately.
A saved session is a value copy. These three rows total 2,157 lines
with overlapping dependencies. No row rises on the interface alone.
See EXPORTS.md for the request and outcome tags.

### cursor

The migration entry now uses shared/session.lsrk in cursor/entry_session.lsrk.
cs_p_boot constructs the CsParser defaults. cs_p_file_request selects
file_all or file_all_raw. cs_p_session_open and cs_p_session_finish drive
the canonical and attribute requests. In parser/migration.rs these
replace the entry and exit decisions, including publication after
partial recovery. Only the requested grammar calls cross to parser.rs.
One file session owns the original lexer count, even if a grammar
temporarily swaps tokens.

Import CsSpanEntry and cs_span_set from shared/locations.lsrk for
name tables in parser.rs and parser/blocks.rs. Use cs_span_find in
place of get. The key stays with its document. cs_p_margin_map already
uses this for parser/migration.rs. Keep the final Rust BTreeMap solely
as the caller's result conversion. Import CsRepairRange and
cs_repair_insert from shared/edits.lsrk for an ordered edit stream.
cs_p_apply_optional uses them in place of migrate::apply_edits for
the parser's canonical option pass. cs_p_retired_id replaces the
Rust predicate in the lexical and file closure adapters.

The first waiting row is parser/migration.rs (315 lines). Its Rust
test module is copied byte for byte. The other parser rows still
depend on grammar callbacks and side state. The map and edit arena
are shared primitives for these rows. Their publication alone does
not finish either parser.rs or parser/blocks.rs.

### migrate

For migrate.rs, import CsRepairRange, cs_repair_after and
cs_repair_insert from shared/edits.lsrk. The canonical pass in
cursor/entry_session.lsrk exercises offset calculation, ordered
insertion and output. For apply_edits_with, add the boundary
visitor at each copy point and retain original source offsets.
The no-visitor path in the parser does not cover that visitor.

## Live File, Expr and Attr exports

The four external requests are in SEAMS.tsv. Vendor shared/document.lsrk
and see EXPORTS.md. Published means the K carrier and its operations are
available. Only a consumer can confirm adoption. The CLI File producer
accepts parser results in source order. The top-level declaration loop,
step integration and normalization still prevent producing an
arbitrary normalized file directly from source in K. No dependent
coverage is inferred from this interface.

## File recovery

Use cs_error_record from shared/diagnostics.lsrk for type-145 errors
and cs_hidden_add from shared/partial.lsrk for type-19 names. The
parser should keep using cs_p_file_refusals, cs_p_merge_refusals and
cs_p_retired_id for deciding which errors are retained. Pass their
IDs at publication. cs_parse_finish consumes the session reply and
borrows the ordered error and hidden IDs. A lexical failure withholds
the File while retaining the edits. See EXPORTS.md for vendor files.
The raw and normalized requests still need their respective grammars.

## Steps merged at e8e8008207

No schema changes requested. The manifest joins after cursor and
members. Use the fresh steps target directory to collect evidence,
as for the other grammar groups. The 128-source candidate includes
six more parser files and 2,187 inventory lines. The top-level
driver still has to dispatch step requests and publish the replies
on the document lease. Compiler 3214567e supersedes the earlier pin.

## Shared reader and expansion interface

The 152-source aggregate through 03cc742837 joins scope and normalize.
Both release targets, the graph and flat checks, and the standalone
document, equality and expanded handle checks passed. The ledger has
61 complete rows (58 at rung 3), six partial and 26 untouched. No
promotion for downstream usage. The separate source-vendor.py closure
includes the joined declaration and block drivers. Use the fresh
entry points and selection rules in EXPORTS.md. Keep the published
record shapes stable when adding productions or expanding calls.

## Consumer checks through ed81f7fca5

The full aggregate check requires the equality, expanded and source
logs. Source reports include 205 comparisons, six storage or
component controls, six selection and cycle checks, 14 operand paths,
six expansion refusals and 16 local action cases. The native replay
must cover their sum. Keep mode numbers and the vendor interfaces
in EXPORTS.md stable. The normalizer check needs to produce its
evidence.json in the fresh work directory printed on its first line.
The current comparison alone has no mutation or three-arm report.

## Consumer replay through d82a7b697f

The shared reader passed 278 Rust comparisons, including all 60
Contract files of 480 bytes or less under the pin's contract tree.
All 326 cases agreed byte for byte between native64 and wasm32.
The consumer log collector accepted these counts and the ledger
rejoined 152 K sources. Controls, operand, error and action counts
are unchanged from ed81f7fca5. These comparisons cover the fields
selected in oracle/source.rs and the first diagnostic on rejection.

## Route, resource, source and region additions

Through 466fea2ea1 the reader consumes route tables, resource clauses
and typed sources. Use the vendor script to pick up source_routes,
source_resources and source_endpoints. The source_lines map in
SEAMS.tsv remains the parser's input line index. In the 104-file
Wasm sample, larger test loans left 26 pending declarations. The
first pending heads were 13 components, five keyframes, four styles,
three collections and one function. See research.md. Keep the
separate compiled document and source-generation checks.

Use cs_expand_checked_regions for the instance behind a conditional
or keyed loop tag. It has a final empty edit Arena[u32]. Read index
tag minus one only on success. A route table is now readable but
its expansion still returns 4. Pending lifting, slot projection
and capture across a loop binder must not silently publish an
expanded component. Keep the earlier calls and layouts intact.

## Consumer checks through 466fea2ea1

The seven source tests passed on all three execution paths. The
release replay now requires at least 339 source projections and
394 native results, including seven region comparisons. Keep the
host counts in oracle/evidence.py and oracle/source_native.rs in
sync with the JS driver. All nine reductions and the single-byte
negative trace were rejected in scratch/fresh/log-audit. The
published layouts and signatures stayed stable through this update.
The separate 152-source ledger check passed. A current combined
evidence.json is still missing, as described above.

## Integration review at 03cc742837 on compiler 3214567e

The published groups still cover all 93 paths once. All 16 groups
have 1,310 to 5,479 lines, with dependencies before consumers.
Keep every path and K record layout unchanged. The inspection
fixture import is fixed at 262fe62bc4. No group edits are needed
for that failure.

### tree

Keep the tuple mapping in tree/schema.lsrk. The reader now uses
optional type 180 rows for ResourceDecl.identity and RouteDecl.parent.
The two Stmt.Call counts remain direct cell values.

### members

Use the u64 argument selector with u32 storage indices. The aggregate
already checks the 007 marker separately. Keep the existing manifest.

### walk

The scratch ledger uses the brief's per-file counts. Keep row IDs
for tuple entries and range IDs for edge lists. No schema change.

### expr

Keep the original EOF count after cs_ex_expand. Use cs_ex_commit
when the parent owns a tree. The child payloads keep the expression
parser's token and argument IDs. No schema change.

### decl

Keep src/routes.rs in this group and src/inline/routes.rs in inline.
The source reader resumes the route and resource parsers with a
32-word checkpoint per live declaration. It keeps completed replies
in a separate loan.

### view

Keep one frame per suspended production and the current callback
layout. Preserve the group's own line counts. Only the aggregate
ledger adjusts them to the brief.

### steps

The shared reader uses cs_st_parse for the launch, font, sound
and test branches. Keep the fresh evidence report and manifest
order. No additional expression ID is reserved.

### scope

Keep the selected motion subset in slots.lsrk. No second motion
join is needed. The resolved dependency is recorded in NEEDS.md.
For a supported screen body, vendor shared/source.lsrk and its
siblings with shared/source-vendor.py. Use cs_source_read for
the raw document. A pending production returns 4 without a File.

### normalize

The raw reader uses cs_source_read without normalization. After
merging and scope resolution call cs_source_normalize with a new
generation. It invokes cs_normalize_merged once. The old generation
remains live. A normalization diagnostic withholds the new root.
Keep the route split step in the fast path. Inline must compare
its route handling against cs_norm_splits before sharing that step.

The current normalize/check.sh ends in oracle/stock.sh after the
driver writes compare.log. The aggregate expects evidence.json
in the freshly printed work directory. Its absence would fail
oracle/groups.py at evidence.read_bytes(). Please run the parity
and mutation stages and generate the report there with both pins,
including the parity.log and seed.log consumed by oracle/evidence.py.
No earlier report is copied into the check.

## All sixteen manifests at aa4e82d684

The earlier decisions for members, walk, expr, decl, view and steps
still apply. No path moves. Only normalize advances to done.

### normalize

The earlier evidence request is resolved in the merged check script.
Keep the separate raw entry and the once-only cs_normalize_merged
call. Keep cs_norm_splits as the sole route split operation.

### inline

Approved. Use the root oracle/join.py with tree and inline in the group
list. It now appends the expansion shapes to the tree tables during
assembly. Use cs_tree_put for types 115 through 119 in shared.lsrk
order. Owner tags 0 and 1 are empty. Tag 2 carries a u32 and a u8.
A present Instance.parent uses type 199. The early set holds type 180
rows. Use 203 for (String, Vec<Instance>), 204 for (String, row 205),
205 for (Expr, Owner), 206 for (String, row 207) and 207 for
(Owner, u32). Keep the existing type 176 for region entries.
Build children first. Use shared/document.lsrk to read the same rows
by cs_ast_child and cs_ast_field. This replaces private expansion
payload copies. Share cs_norm_splits with normalize.

### tree

Keep tree/schema.lsrk as the AST prefix. ID 202 remains absent.
The shared extension lives in shared/expansion_schema.py and is
checked against the published K document reader. No tree edits
are needed. The standalone tree boundary case still applies.

### scope

Keep the motion subset in slots.lsrk. Publish appended text ranges
with kind zero for clock, rescope and screen generation.

### substitute

Keep the manifest and existing field shapes. The aggregate resolves
claims by path and preserves the brief's per-file counts.

### format

Keep parser replies as caller loans. For supported raw and normalized
files use cs_source_read and cs_source_normalize from shared/source.lsrk.
Keep explicit refusal for unsupported productions. No schema change.

### migrate

Keep cursor and shared/edits.lsrk in the join. Keep formatter requests
distinct from parser replies until the formatter can complete them.
The evidence collector now checks the Rust revision in the rust field.

### parse_cases

The root stages the harness in its own workspace with RUST_TREE set.
Keep the harness out of the production join. No schema change.

### cursor

Use shared/writes.lsrk with shared/document.lsrk and shared/locations.lsrk
for CollectionSyntax.writes. Call cs_writes_begin once per lease revision
with an empty CsSpanEntry arena. Use cs_writes_set or cs_writes_read
from tuple 186 and cs_writes_get with a Span row. Replacement retains
the original key and the last CollectionWrite. Drop the arena on release.

## Imported parser operations

Use [the parser recipe](EXPORTS.md#parser-calls-for-independent-k-modules)
to generate the matching K siblings. No host adapter is required.

### cursor

Use children.lsrk for the shared block, item result and discarding
callbacks. cs_child_next and cs_child_resume alternate with a single
saved CsParser per active child. Keep each isolated side buffer
separate. Use pending.lsrk for the pending free and method call
arenas, including argument IDs, edit bounds and stable resolution.

### expr

Pass the live pending prefix from cs_p_expr_effects to cs_pending_receive.
Keep the EOF count and the argument-list loan. The parser module exposes
cs_ex_parse and cs_p_attr_value on the same state layout.

### decl

Use cs_child_block, cs_child_next, cs_child_resume and cs_child_close
from children.lsrk for block item callbacks. Keep the declaration
checkpoint beside that child. Use cs_p_action from parser.lsrk for
supported nested statements. Collection writes still request a child.

### view

Use cs_p_attr_value from parser.lsrk for the grammar's attr_value.
A whole negative number retains the minus occurrence. Unary references
and compound expressions keep their shape. The result precedes the
attribute's unit check.

### migrate

Use cs_p_source_text from parser.lsrk for the lazy line table and
numeric or margin spellings. Keep one state and lines loan per source.

### lex

Use parser.lsrk for the runtime Span constructors, compact formatting
and coordinate stream in place of host projection. Keep the caller's
hasher, flags and const contexts outside these runtime operations.

## Declaration and view child operations

### decl

Import cs_p_decl_loan, cs_decl_parse, cs_decl_step and cs_decl_query
from the generated parser.lsrk. Keep the 32-word checkpoint private
to that declaration. Resource request 3 can call cs_view_step with
operation 10 for the target. Keep your four-word replies. Do not copy
adapter-owned private row IDs to a File.

### view

Import cs_view_step, cs_view_packed_step and cs_view_capacity from
parser.lsrk. The packed step's short-loan retry restores the original
frame. The resource consumer now tests both an endpoint alias and a
qualified fallback with a real declaration suspension.

### steps

Use cs_steps_parse from parser.lsrk with the existing steps loan
layout. No operation numbers changed. The shared source entry
continues to call the internal production directly.

## File keyframes

### view

The shared source reader now uses cs_p_keyframes_decl directly.
Keep selector triples and attribute token order. CS_VIEW_VALUE calls
the expression parser and numeric folding before the physical unit
check. The parent records the resolved tag in frame word 5. The
declaration name is recorded only after the block succeeds.

### normalize

Keyframes arrive in File field 12 with type 179 selector rows.
Use the same merged entry for these documents.

### parse_cases

Use shared/source-vendor.py for keyframe source tests. The release
suite compares the numeric payloads, ordering and refusal locations.

## Constant styles in the File reader

### view

cs_source_style in shared/source_styles.lsrk drives cs_p_parse_style_vnext
and cs_p_parse_indented_style_rows_pub. Leave the key offsets and first
repeated index in source order. The reader supplies the owner spelling
and restores the parser and document offsets after a disabled row.

### normalize

Read File field 7 for the type 29 declaration list and field 3 of
the style for its attribute list. Each retained attribute has a written
flag and a source extent. Inherited and parameterized styles remain
pending in the source reader.

### parse_cases

Use shared/source-vendor.py for constant style files. The first
diagnostic includes the original spelling, source and position.
A later invalid value precedes duplicate checking in the same block.

## Signature failures

### parse_cases

cs_source_read now reports malformed function and action signatures,
repeated parameters, retired return syntax, writes clauses and missing
function bodies. Repeated names use the second site and cite the first.
Keep status 4 for refinements the source reader cannot publish yet.

## Element arguments and margin text

### migrate

Read NameSpans field 3 on a successful cs_source_read lease. Type
174 pairs contain the attribute span and a type 201 value holding
the source span and original spelling. Use the first line's end
column for a multiline value. A disabled File declaration still
contributes migration spelling. A skipped view section does not.

### parse_cases

The File reader accepts positional values after named attributes,
platform names, bare autofocus and empty props, inject or provide
sections. It reports unquoted lengths and retired else-if syntax.

## Task schedules in the File reader

### decl

cs_source_task drives cs_p_task and cs_decl_more_task. Request 4 uses
cs_p_parse_duration_expr with a fresh expression log boundary. Gate,
key and option expressions use request 1. Keep the saved header and
option tail offsets for subsequent expressions.

### parse_cases

Use cs_source_read for mount, gated and keyed task headers and
every, after, frame and change entries. The schedule kind is the
scalar in field 1 of type 52. Row 183 holds the duration expression,
action spelling and timer keyword span. Options are type 184 triples.

## Action writes

### decl

cs_source_write drives cs_p_collection_write and request 2 through
cs_p_call_args. Keep the token for the optional result and the target
and operation tokens. The File producer uses the collection operation
ordinal in type 70. This release covers action body entries directly.
Nested collection children in statement controls still return 201.

### parse_cases

cs_source_read publishes action writes in NameSpans field 5. Read
CollectionSyntax field 1 into cs_writes_read. A disabled statement
can leave a command in the captured body while the map entry and
extent disappear, as in the pinned action_body implementation.

## Collections in the source reader

### decl

cs_source_collection_parse replays cs_p_collection and
cs_p_collection_write with a single four-word argument reply. Keep
the order of the field mapping chain and the optional second key.
cs_source_implicit_key uses cs_p_implicit_collection_key for forward
references. Earlier declarations are available as type 68 rows.

### normalize

Read NameSpans field 5 as optional CollectionSyntax. Its three lists
contain declarations, writes and implicit read sites in that order.
The read site preserves the occurrence of the list expression.

### parse_cases

cs_source_read now handles origin and served collections, partition,
field mappings, duplicate declarations and iteration with omitted
single or composite keys, including forward references. Inspect the
raw File before normalization to compare original span occurrences.

## State and part blocks on elements

### view

cs_source_state uses cs_p_state_part and cs_p_part with frame slot 1
at the opening punctuation. It supplies accumulated keys and handles
CS_VIEW_ATTRS with the same expression reader as a continued line.
Status 107 updates the key before resuming the frame.

### parse_cases

cs_source_read now handles continued lines after a trailing colon,
parenthesized arguments followed by continuations, element states
and parts including combined slider selectors. Read type 55 field 0
for the prefixed key and field 2 for the original property site.

## Option and pattern views

### view

cs_source_match drives cs_p_node_match to completion with the parser
and view stack borrowed from cs_source_view. Each suspended child
holds a separate frame. It resumes after an empty arm too. Requests
for patterns go to cs_p_parse_match_pattern. Earlier frame slots 0
through 23 are unchanged.

### parse_cases

cs_source_read now handles option and pattern arms including nested
views and disabled enum arms. The invalid arm in match state now
returns the pinned syntax-expected diagnostic. The regular reader
check compares 164 pinned files up to 3,584 bytes plus focused cases.

### normalize

Type 54 tags 5 and 6 are live in the source reader. The option
binder links to the match site in NameSpans. Disabled pattern arms
do not enter the final type 82 list or the expression side tables.

## Statement children in the File reader

### cursor

The standalone cs_p_action response 201 remains a request for a
collection-aware caller. cs_source_statement in shared/source_writes.lsrk
now supplies that caller. It uses cs_action_step for each control frame,
cs_action_run for ordinary leaves and cs_source_write for the collection
child. The write and its extent share the action map checkpoint.

### decl

cs_source_collection_parse leaves write argument effects in expression
order until the surrounding action commits. A declaration's argument
list still translates its own effects. No change to operation 2.

### parse_cases

Use cs_source_read for writes nested in if, elif, else and both kinds
of match. The source probe compares the write map and command names
and arities through nested arms. It includes a disabled body and
disabled suffixes.

## All pinned Contract source fixtures

### decl

cs_source_binding now calls cs_p_persist_word. It emits type 40
under Component field 6, preserving the keyword site and source
order. A disabled state rolls back the persist entry as well.

### view

cs_source_heading uses cs_p_heading_tag to reject the first role or
aria-level conflict and materialize both implicit attributes. The
reader folds elif branches as singleton otherwise lists. A suspended
view let resumes at its parent's dedent via cs_p_parse_view_let_header.

### parse_cases

The regular source check compares all 210 pinned Contract files,
including the 46 larger examples. Read element, arm and let details
in the projected type 54 tests. Status 4 is exercised separately
with an unsupported section. This check compares selected fields.

### decl

The File reader now drives cs_p_property_decl and cs_decl_more_properties.
Operation 8 supplies a K expression row. The reader checks old() in
operand order before replying. The declaration log of method-shaped
calls omits old(), so that log alone cannot answer this request.
Publication copies types 71–74, 76 and 77 out of the scratch arena.

### parse_cases

Use File field 24 for property tests. The shared suite adds eight
property files from semantics, the Caltrain test file, all ten test
variants, disabled declarations and ordered component errors.

### view

cs_source_theme drives cs_p_theme to completion and reports a
non-string at the expression's own site. cs_source_profile drives
cs_p_color_profile and shares cs_source_literal_line with styles.
The view owner checks descriptor uniqueness. cs_source_repeated
compares complete dashed names against committed profiles only.

### parse_cases

Check field 14 for profiles and field 15 for theme entries. The
source corpus now includes apple-vectors, the window appearance
fixture and the launch fixture. The probe output is 4096 bytes
so endpoint lines longer than 512 bytes can be checked in full.

### expr

The source reader calls cs_p_parse_slate_style_when twice. A request
for child 9 parses the nested style rows. Only the completed child
attributes reach the reduced_motion list on StyleDecl.

### view

cs_source_style_params answers the CS_VIEW_TYPE requests of
cs_p_parse_style_vnext. Its body distinguishes CS_VIEW_LITERAL
from CS_VIEW_VALUE and handles CS_VIEW_WHEN and CS_VIEW_REDUCED.
Use File field 7 to read the completed style rows.

### parse_cases

The regular source driver now scans another 933 pinned inputs. It
compares 925 of them with Rust. Eight are listed in the unfinished
map and must stop at a specific token and production while the Rust
parser succeeds. That count is separate from the comparison total.

### view

cs_source_assert and cs_source_data answer the expression and type
requests for cs_p_parse_assert_decl and cs_p_parse_data_decl. The
assertion temporarily sets stop_before_strict_eq on the left side.
Read type 84 through NameSpans field 6. It is absent on files that
have no extension declarations. Assert scenarios and data refinements
remain pending here.

### decl

cs_source_route_attrs now replies to request 9 with the positional
count and token and identifier pairs after the attribute records.
The declaration owner decides whether each positional names the
screen. This also covers a screen after render=build or pages=expr.

### parse_cases

Caltrain, Fieldbook, Shop helpers and the static blog now enter Rust
parity. The unfinished map now lists Caltrain widget, Shop app,
Shop parts and Shop product. The Rust projection includes the
trailing screen and every route field name and expression site.

## Production join with all sixteen groups

### inline

The production graph supplies cs_norm_row7 from shared/inline_rows.lsrk.
The constructor was removed from normalize/objects.lsrk in ade709ca63.
The staged inline probe links the same constructor. Use cs_norm_splits
from normalize. The shared expansion schema covers types 115 through
119 and pairs 203 through 207. Test identity replies stay out of the
production graph. The group remains open for expansion orchestration.

### substitute

The production join includes the group and its four rows. The
substitution workspace needs translation from the normalizer offsets
before it can answer the pending inline requests.

### format

Keep the CST as the source for concrete origins. The production join
includes the formatter without replacing the cursor CST.

### migrate

The join puts shared/edits.lsrk and cursor before the rewrite passes.
Full document and formatting replies remain an integration boundary.

### parse_cases

The staged check retains all nine Rust suites. Their inventory status
is replayed, separate from completed source files.

### inline

shared/guard-vendor.py exports the guard traversal on the original
document. Its private object index is the first allocation made by
cs_norm_read. Keep that relationship when changing the reader. The
public result contains declaration text IDs in predicate order after
sorting and deduplication. No normalizer offset escapes.

### view

cs_source_preview resumes the existing preview parser with the
ordinary view body reader after indentation. Its disabled providers
do not contribute bindings or side-map entries. The lexical style
frame does not reserve an extent of its own.

### decl

cs_source_publish_type walks the parser's circular action parameter
list in source order. The completed type's temporary depth and parent
slots are reused only after cs_p_type_expr returns.

### view

cs_source_api resumes cs_p_parse_api_decl with source type and line
results and writes the lowered rows to File. The source reader now
supports chrome declarations, including last-field replacement.
The Shop app comparison includes all API lines and both ordered maps.

### parse_cases

The extended reader exercises all 1143 pinned .contract inputs. Keep
the independent replay and status 4 checks for unsupported productions.

### substitute

shared/action-vendor.py now extracts cs_su_resolve and cs_su_hygiene
with their dependencies. The checked action graph stays available
alongside its hygienic copy. The lease adapter converts private clone
order to document postorder and keeps authored IDs stable.

### inline

Run cs_expand_action_roots once on the sealed checked view to get
both Component IDs. The selected root and field 10 owners move
together. Local diagnostics precede use-site errors. The operation
accepts lifted action owners and keeps their instance numbers.

### substitute

The shared action vendor also links cs_resolved_derives. Consumers
can prepare the component bindings once on a normalized lease.
cs_expand_prepared_tables reuses that plan with a separate environment
for each instance. Errors are emitted on demand in use order.

### inline

The checked shared walker now installs lexical names for keyed loops,
view locals and option matches, including names bound at the root.
The immutable input walker still has no way to allocate new spellings.

### Scope animation roles

The crate join replaces the standalone scope/slots.lsrk input with
shared/motion_slots.lsrk. The owner also supplies typed edits in
shared/motion_slot_edits.lsrk. See EXPORTS.md for the packed ABI.
Keep one state implementation per build. The scope group's private
mutation and replay inputs remain local to that group. The lead runs
its Rust roles probe and Wasm replays against the production graph.
