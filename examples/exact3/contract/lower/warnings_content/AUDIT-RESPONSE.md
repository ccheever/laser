# Response to the independent warnings_content audit

## Second audit at 1c41d56111

The reviewer found a real sound-message error. The parser in the pinned
Rust tree requires a return type and uses `string`. The repro therefore uses
`fn p(x: string, y: string) -> string = "assets/" + x + "" + y + ".wav"`.
There is no sound declaration. I called the public Rust `warnings()`
entry and checked its diagnostic against the harvested visitor record.
Before the K change the isolated replay reported
`FAIL test_cl_wc_cases_0` on Pilot, native O3 and ASan/UBSan. The
old native reply fit in a deliberately short buffer and returned 294
where the harness expected 4294967294. Linking the old archive to the
new Cargo fixture also produced the one-hole diagnostic.

| Finding | Change and regression check |
|---|---|
| G1 | `cl_wc_pattern` remembers the previous piece kind. Empty text terminates a run of holes without writing a byte. Rust and K display `assets/${…}${…}.wav`. The public test covers six expressions and three declaration sets. Fault 45 restores the lost boundary. |
| G2 | `boolean_hidden_and_swipe_order` compares Boolean false and true on empty buttons. Only false produces `lower-control-unnamed`. Fault 46 drops the tag check. |
| G3 | `part_cases` crosses transparent and white backgrounds at both section depths in an inset-grouped list. The outer section decides. Fault 47 keeps the inner one. |
| G4 | The swipe fixture tests a template name and a literal in both sibling orders. With a template, placing the row first avoids a warning. Placing the sibling first produces one. Fault 48 overwrites the first match. |
| G5 | The group now ships the exact upstream num/records.lsrk with NumAction. The standalone check pins its digest and compares upstream bytes where present. The parent join selects its own shared declarations via base.txt. See NOTES.md for its older unused record set. |

[The boundary fixtures](oracle/boundaries.inc) and
[the four deliberate faults](oracle/mutations.py) run in the normal check.
The new corpus preserves all 3,944 earlier requests and adds 55. The
additional sample exposed cases involving media sources and assignments,
a text fragment ending in .wav inside a longer template, virtualized lists,
child placeholders, image name endpoints and malformed part projections.
The next sample refused each. [The two equivalent comparisons](mutation-survivors.tsv)
are the remaining survivors.

The replacement suites compare complete results for each test, including
visitor outputs and the final filtered list. The [adapter controls](oracle/replies.py)
exercise each of the 16 diagnostic operations and 15 helper entries in
isolation. Each control first passes with its ordinary K return. The
binding then calls K and discards the warning count or changes the helper
return. A caller that ignores the result and substitutes Rust's answer
would make that control pass unexpectedly and fail the gate. This tests
the caller in the compiled Cargo binary. It supplements direct ABI skips,
the count substitution and the short-buffer checks.

The independent review confirmed six files directly. It inferred two
others, miswiring.rs and text_styles.rs. These changes are lane evidence
pending independent review. Production still uses Rust. The counts.rs
dependency and the single-projection size limit remain open.

## First audit

The review at 03cc742837 found four accepted mutations and no
different answers on its unmodified comparisons. I reran its seven
mutations against the earlier vector set. Only m1, m4 and m7 failed.
The new Rust capture added 60 distinct requests and retained every
old request. [The replay](oracle/mutations.py) now requires all seven
faults to fail on each check. It also varies all three luminance
coefficients in both directions. The capture and replacement Cargo
runs both exercise [the boundary cases](oracle/boundaries.inc).

| Finding | Change and repeatable check |
|---|---|
| F1, m2 | Call dark_accent_fill with #04a4b7 and #059fdc, their near-threshold controls, #ff28ff, #ff29fe, #a6961b and #a8952c. Test each as both arms and beside black in each order. Faults 34 and 40–44 cover ±0.0001 for each coefficient. |
| F2, m3 | Test two qualifying parts for each of disabled, checked and active. Reverse source locations, add an active cursor distractor and supply or omit the matching read. Assert the first qualifying span. Fault 35 drops the first-site guard. |
| F3 | The live adapter passes source ID, line, column and end column. K assigns classes in cl_warnings_span_keys. Only the Rust oracle uses a BTreeMap. The native harness reconstructs the classes from scratch, the live probe checks duplicates and two distinct coordinates and [the K test](oracle/span_bounds.lsrk) forces collisions, short storage and malformed projections. A skipped span call fails replay. |
| F4 | Refreshed the nested schema/common.lsrk from kernel/schema. Full checkouts check both upstream copies byte for byte. A staged lower tree checks the same pinned SHA-256 without access to kernel sources. The group build runs test_sc_capacity. The aggregate join uses the lead's shared schema via base.txt, so it has a single definition. The lead's copy still uses the earlier equivalent predicate. Snapshot 007 has 17 matching base files and no group entry in STALE-BASE.tsv. |
| F5 | Used WORKAROUNDS.md R1–R13, SILENT-FINDINGS.md and COMPILER.md Update 7 from the coordinator's KPORT directory. The old workarounds path is obsolete. No check depends on these documents or on a lane path. |
| F6, m5 | Construct a literal href of exactly #. The fixture shorthand for # would create a binding. Vary empty, #, #x and x against empty and nonempty target IDs with a foreignObject. Assert the use span. Fault 37 rejects the one-byte href. |
| m1, m4, m6, m7 | Faults 33, 36, 38 and 39 cover an empty dark arm, source disagreement between copies, a second comma at the last inner byte and an unmatched closing parenthesis. Fault 36 targets the agreement check in the new index. |
| F7 | A pending-node stack processes states and sounds in reverse child order. SVG frames propagate context and descendant information once. Open-addressed tables compare exact target bytes and deduplicate emitted spans. A style lookup borrows one query and the existing table. The style stress test, [shift test](oracle/style_bounds.lsrk) and [wide comparison](oracle/wide.rs) cover these paths. |

## Additional checks

The live tests observe positive results for every ID the audit called
out, including both list warnings, press on a non-control, misplaced
navigationSplit and image source. The stock test counts exclude these
extra assertions. The generated binding bypass checks include the
borrowed style lookup and the span-class entry.

Diagnostic calls return a terminal job refusal on failed scratch
growth. Only output shortage asks the adapter to resize. The adapter
caps growth at the largest representable reply and checks projected
row extents before appending. The bridge still uses u32 offsets.
A projection over 4 GiB cannot cross this experimental ABI.
Short output and malformed input are tested. I did not induce physical
allocator exhaustion or build a 4 GiB projection.

A new sampled fault disabled the right shift on sorted insertion.
The first regression test missed it because the displaced key had
offset and slot zero and unused storage was already zero. Filling
unused slots with the absent sentinel exposed it. The repeated
sample rejected the fault. A count walk mutation also treated a named event like an anonymous literal. An explicit provider-request assertion now rejects that change. The first round’s equivalent change is
[documented](mutation-survivors.tsv).

Run `./check.sh` for Rust capture, replay, ABI faults, generated
comparisons and the replacement Cargo suites. Use `./check.sh k` with
RUST_TREE unset for the committed corpus. The exact counts, raw
measurements and remaining contract-types dependency are in
[REPORT.md](REPORT.md), [research.md](research.md) and
[NOTES.md](NOTES.md#for-the-lead). The 481 lines in counts.rs
remain partial.
