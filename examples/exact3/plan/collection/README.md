# Collection plans

The [item map](../README.md#srccollectionrs) names the public entries
for collection declarations, write sites and the body gate. The
declaration uses the shared records in types.lsrk and the generated
envelope field readers in envelopes/fields.lsrk.

| State | Ownership and transfer |
|---|---|
| Input and declaration | The candidate borrows one immutable input. Text, order and pointer spans refer to that slice. The candidate owns the site, entity, served and pointer arrays. Hold the input through error formatting or successful use. |
| Write sites | PlanWriteSites.rows selects an owned range in Arena[PlanWriteSite]. PlanWriteSites.work indexes a pair of u64 counters in the work arena, visits first and encodes second. PLAN_NONE disables charging. Cloning copies the rows and shares the counter index. A scope owns all copies and releases the work arena last. |
| Pointer parsing | The caller supplies an output byte arena and a span arena. The parser rolls both back on invalid input. A conflict check uses independent token storage and sorts token sequences in UTF-8 byte order with field place as the final tie breaker. |
| Envelope | The selected reader checks the declaration and body guard before ordinary plan admission. Keep the encoded and normalized region kinds separate. The private candidate owns decoded tables, cells and spans. Only an admitted result transfers them to a PlanCollectionPlan. |
| Classification | The account group owns account policy, paging, resource classification and units. It may read the admitted plan through PlanCodecView, Arena[PlanTable], Arena[u64], Arena[PlanText] and the matching input slices. Header strings and pool strings can have distinct stores. The account and paging fields are indices into separate candidate arenas. A missing index is PLAN_NONE. |
| Failure | The checked result is PlanCollectionError. Tags zero through three mean success, format failure, named collection refusal and product link refusal. The reason number is the one-based Refusal declaration order. Preserve the plan error, name and source spans until reporting is complete. |

The same session supplies the work arena and every site view. Access
and equality charge all exposed sites even if the first row differs.
The feature-off path uses no counters. Charges wrap as u64 on native64.

Run `./collection/check.sh` in the lane environment. The write-site
probe links exact-plan and includes the unmodified counter module
under the same parent visibility to sample private encodes. The 50
observations cover five row counts. Two tests run on all three arms,
including private checks of invalid handles, wrap and disabled work.
Six edited programs must fail. The oracle has 1,687 lines and the shell
launcher has five. Rust can also share counters across threads with
atomics. K serializes the charges in one session and represents row
access as ranges. plan_write_sites_edit copies a private, resizable candidate and charges
one borrow. plan_write_sites_publish replaces just that clone's range.
The same owner releases superseded storage with the arena.

The pointer probe supplies 228 paths and 314 sets of field pointers.
It builds both record shapes with the Rust builder, passes their
encoded tables to the K reader and compares each selected error slot.
The parser preserves empty tokens, UTF-8 bytes and embedded zeroes.
The path check sorts field IDs with a stable merge over token spans.
A field's optionality may differ while its carrier is identical. Both
the scalar and the optional scalar then compare as the same kind.
Six edits target escaping, depth, root, kind, prefix and tie handling.

For the outer declaration pass the harness records 454 observations
from all four public Rust readers. A body with a distinctive unsupported
version identifies progress past framing. A frame mismatch checks the
tag, name, reason, nested plan error and both operands. Accepted frames
reproduce the exact block bytes. The counter examples include zero and
multiple declarations with the same otherwise valid payload. Eight
edits cover magic, selection, count, pitch, projected order, trailing
bytes, admission and arena rollback.

## Body guard

The guard reader checks sparse directory entries and borrows just the
rows through nodes. An EXCL input expects kind 255. An ordinary body
expects kind 2. Use plan_collection_body_space to size the u64
workspace for header slots and repeated write pairs. Only a successful
guard pass returns a byte offset for rewriting that kind. The ordinary
decoder applies the base mask to the normalized copy.

The private Rust oracle compiles the original body.rs with the pinned
parent's generated constants and two private functions, alongside
the stock public reader. It checks all 251 accepted fixture calls
(66 distinct envelopes), truncations and corruptions and one million
seeded changes. The test trace keeps 30 representative inputs with
the complete result tuple. Every accepted case compares the guard
offset. Every refusal compares its kind and operands. Eight deliberate
edits fail in the three-arm replay.

## Admission

The inner plan borrows the normalized bytes and its declaration borrows
the original EXCL input. plan_collection_plan_decode_with stages both
views, discards staged tables on refusal and publishes only after all
three passes. Use fresh table and text arenas. Capacity diagnostics
carry required and supplied lengths. The table field selects normalized
bytes (0), codec projection words (1) or map words (2). The map is reused
after the guard. The argument pass indexes each distinct offset, counts
the initial pool scan and framing check, then reads each distinct Set
draft once. Scratch lengths are measured in elements.

The reader probe at 7e9f73504 compares 472 calls from four unchanged
test binaries and all four selectors on 66 distinct accepted wires.
Of 736 calls, 297 succeeded, 153 had format errors, 275 named the
collection and 11 required different product links. The native run
compares ordinary plan encodings, name bytes, reasons, plan error
operands, projected order, notebook stamps, two argument visit counts
and each site's changed field numbers and instruction count. The
three arms replay 35 cases. The later writer and generated inputs
have separate checks.

## Publication and display

plan_collection_plan_encode accepts the first declaration and the
length of the caller's declaration list. The count check precedes
access. A single declaration incurs one encode charge. The caller
supplies an ordinary body scratch slice. K locates the region kind,
validates the original tables, patches the private body and appends
one EXCL envelope. A failed append rolls back to its starting length.
plan_collection_plan_from_plan retains the original declaration and
the input plan stores. Moving a decoded view transfers the normalized
loan along with the table, cell and span stores.

plan_collection_error_display uses source for the name and resource
for the account source. The three resolved labels have the same order
as plan_semantics_display. The nested write-site operation is outside
the plan schema. Its two labels are resolved directly by K. Six names
exercise all 24 reasons, product selection and two further plan errors.

SelectCollection is a product-supplied trait. PlanSelectCollection
names a checked generation. The linked implementation supplies
plan_select_collection_select and retains the admitted plan until
the selected product releases it. The implementation in the pinned
tree belongs to engine/origin/src/links.rs.

## Cargo link

The 245 lines in oracle/adapter replace body.rs and the two public
pointer parsers in a private workspace. The Rust side passes header
IDs, entity lengths, optional IDs and row words. It retains the
atomic observer under account-work. K determines charge, guard offset
and refusal. The ordinary plan and remaining methods still come from
Rust for this substitution. The test checks every active exact-plan
case, the counted collection suite and three contract-lower suites.
An omitted guard, token reader or GraphQL selector must break an
otherwise successful caller.
