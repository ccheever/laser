# Development design sessions

This group owns web/src/tokens.rs. See [coverage](coverage.csv) for
implementation status. The table maps the Rust interface to K and its adjacent owners.
Use the lead's types.lsrk unchanged. A zero optional index is absent.
An edit borrows its generation until dropped or consumed. Only a successful
publication or an accepted edit can promote a candidate. Reset invalidates
all outstanding candidates even when their source text still matches.

| Rust | K | Ownership |
|---|---|---|
| retained | web_design_retained | Design writes the region function into caller storage |
| EditScripts, Store, Compare, Default, route | WebEditScripts, web_design_route, WebDesignLog | Installed shape owns five parts and optional tab policy per file. Comparison holds a baseline identity, last verdict per file and cumulative byte count |
| Shape, take_shape, pair_color, sheet_change | WebDesignStyles.add, assess, fork, document | Native K owns the environment, mode CSS, sheets, paired names and shadow alternatives. The census supplies initial rows. |
| Range, shape, transition, selection and import failures | web_design_error | Native K renders 31 forms into one caller loan. |
| Design, read, read_fragment, read_session | WebDesign, web_design_read | Session pins launch and current source, imports and selected design. Fragment and selection are session options |
| launch_copy, accepted_copy, replacement | web_design_copy, web_design_replacement | Fresh session owns new revision and pins the selected immutable inputs and cache |
| publish | web_design_publish | Publication supplies build results. Design promotes the successful launch and isolates accepted paint |
| prepare, prepare_token_edit, prepare_ranged_token_edit | web_design_prepare_token_edit, web_design_range | Preparation owns the speculative rewrite, comparison and table. prepare checks imports first |
| prepare_source_edit, edit_tokens and timing tables | web_design_payload, web_design_table, web_design_event | K quotes, orders and reads the fields. The caller lends typed sites, receives events and constructs the public Value. |
| TokenEdit, table, design, design(), requires_reopen | WebTokenEdit.table, .design, .reopen | Checked candidate pins design, shape, assets, paint and base until consumed |
| accept_token_edit | web_design_accept_token_edit | Session invalidates siblings and promotes only an in-place edit |
| selected_design, source, app | WebDesign.design_path, .current, .source, .app | Read-only session views |
| source_at, source_overlays, check_imports | WebDesignImports, web_design_source_at, web_design_overlays, web_design_check_imports | Session owns ordered import preimages. Entry comes first |
| prepare_source, prepare_source_edit, prepare_checked_source_edit | web_design_prepare_source | Preparation checks selected path, compiled preimages and compatibility before transferring the candidate |
| SourceEdit, table | WebSourceEdit.table | Candidate pins source, imports, assets, shape and paint at base |
| accept_source, reset | web_design_accept_source, web_design_reset | Session advances revision and promotes a checked source or restores launch pins |

## What runs

K owns route folding, five-part and viewport equality, per-file verdicts,
script work counters, dial range parsing and insertion, the retained region
bytes and the edit and timing tables. K also chooses the first shape refusal,
in-place edit, sheet update or reopen. The portable projection uses path handles
interned in the caller's filesystem namespace. The import map lends rows
in path order. The first overlay is the entry. K compares pinned bytes,
chooses the slot to replace and returns a new projection.

The transition functions operate on the shared WebDesign, WebSourceEdit
and WebTokenEdit records. Do not recycle a revision while a candidate
refers to it. Keep a launch pair immutable. The caller issues a fresh
revision and supplies the payload handles from a successful build or edit.
A rejected transition leaves the accepted state intact. The relative-slot
ABI in session.lsrk is the native bridge for an existing Rust owner. Only
slots selected by a successful call may move into the accepted generation.

In the native owner variant, WebDesignLog owns the live row arena
and its bytes across calls. A comparison store holds file names and
verdicts. It charges all candidate bytes, including repeated keys, and
never retains a candidate script. An index maps a file name to its current
row. Replacing an installed key reuses its bytes, moving the following
rows only for a length change. The owner keeps peak live capacity. The adapter lends a packed
route, keeps the generated session alive and forks on the first write
to a shared baseline. A copied verdict table inherits its prior charge
once. The portable variant borrows pinned buffers from its caller.

The native variant also uses WebDesignImports and WebDesignStyles. Both
import the numeric row from [design_rows.lsrk](design_rows.lsrk). The
import owner compares Unix components over raw bytes and binary searches
its retained row arena. It moves the suffix and updates every displaced
offset on edits. Bulk collection replaces the spelling of an equivalent
path. A checked replacement preserves it. The caller pins one packed byte
buffer because [owner slices cannot escape](repro/source_borrow.lsrk).
The public read_session still consumes the original map at entry.

WebDesignStyles owns both bytes and rows. The native bridge supplies
census entries once. The owner keeps field tags separate and compares
UTF-8 keys as bytes. A comparison uses a transient loan from the second
owner. A paired edit creates an independent candidate, adds the paired
name and emits the scheme rule. The caller drops refused candidates.
For a single native table Rust keeps no shape map or verdict cache.

Large fields use [script pages](oracle/adapter/pages.rs), the
[import directory](oracle/adapter/imports.rs) and
[style pages](oracle/adapter/styles.rs). To bound generated owner loans,
the adapter switches before a script charge exceeds 1 GiB, an import
buffer exceeds 256 MiB or a style charge exceeds 64 MiB. Script and
style charges include row space. Rust owns the directories and the
cross-page comparison, ordering and accounting. For edit Values a
separate 8 MiB budget includes metadata. K emits the table envelope
and ordered fields. Rust fills large fields from smaller K documents.

The Rust side still keeps Arc revisions, host paths and borrowed text,
asset and paint handles. It runs std::fs calls, timing, Contract sessions
and publication. The [Value adapter](oracle/adapter/payload.rs) lends
style, site, Shift and dial fields. It converts resolved K events into
serde_json::Value. K writes and reads exact quarter steps from −1 to 1
through float tag 11. The host retains other pre-existing floats, nulls
and subtrees at depth 120 during conversion. The K imports come from the web lead’s base modules.
See [the remaining typed input requirements](NOTES.md). Dependency diagnostics
and file errors also have host formatting. The full web suite exercises
a smaller adapter. See [notes for the lead](NOTES.md) and the
[experiment](research.md). Keep shipping Rust.

## Reproduce

Use the environment in [PORTING.md](../../PORTING.md). Set RUST_TREE
to the pinned Rust checkout and use absolute scratch paths for
CARGO_TARGET_DIR and LASER_CACHE_DIR. Run one command at a time.

| Command | Checks |
|---|---|
| ./check.sh build | Standalone release with frozen sibling types and the current matching base snapshot. No Rust source needed. |
| ./check.sh replay | Committed answers and private boundary checks on native O3, sanitizers and Pilot. |
| ./check.sh joined | Use the lead’s assembler on embed, edits, publication and design. Check native and wasm32 exports and run the embed calls. |
| ./check.sh local | Regenerate Rust answers, compare vectors, run the seeded native comparisons and refusal checks, replay and run the same tests as wasm32 exports in Node. |
| ./check.sh routes | Measure packed and streaming script comparisons, including separate peak RSS and scaling runs in routes.json and scaling.json. |
| ./check.sh maps | Run paired map and style timings and peak RSS measurements into imports.json and styles.json. |
| ./check.sh audit | Reuse pinned mutation samples with matching source, test and vector fingerprints. Run kmutate on changed implementations. |
| ./check.sh bench | Record alternating pairs for retained regions in baseline.json and edit tables in values.json. |
| ./check.sh | Run local checks, linked and reference Cargo suites, bypass control and mutations. Write evidence.json and require equal failure names and test totals against stock. A passing comparison leaves the underlying Rust failures open. |

For a separate investigation of the variable matrix failure, run
`TMPDIR="$CARGO_TARGET_DIR/web-design" python3 -B oracle/matrix.py`
after the main check. It stages stock and linked sources in the same
scratch workspace. It records the isolated case and a traced token_shape
control separately from the full suite. The report writes all observed
totals and failure names before rejecting any difference.

The broad link replaces the design decisions and uses the edits group's
K range writer. The supplemental link adds K source projection, direct
script lookup, verdict storage, the full paint adapter and the Forma
edit job. A further native variant uses a generated K owner session
for scripts, verdicts, imports and shape data. It also renders refusals in K. The production code and the test
fixtures stay separate. Every configuration uses a scratch copy of web.
The supplemental run also stages a private copy of forma. The reference
and every original Rust test file stay untouched.

The [return probes](oracle/challenge.py) run Cargo-built test binaries
twice per challenge. Each selected baseline must pass. Changing the
successful K return must make the same test fail. A separate Cargo
build runs a deliberately defective pair_color that calls K and uses
the pinned Rust decision. The wire test must catch it even though the
ordinary paired-sheet result is right. The file inventory is checked
after the Cargo calls.


## Evidence boundaries

See [the audit response](AUDIT-RESPONSE.md) for the zero-coordinate
contract, compiler reproducer, per-entry return controls and separate
Cargo site traces. The native owner and the batch fold index file names.
The packed streaming adapter scans the borrowed log.

There are 1,358 lines of production K here, excluding vendor copies.
The adapter has 1,572 lines of Rust and 339 of Python. The rest of the
oracle has 2,294 lines of Rust, 1,695 of Python, 1,132 of K test fixtures,
14 of JavaScript and a seven-line shell driver. Sibling scaffolding
includes edits' 56-line range adapter in the broad build. The extended
build uses its full 1,067 lines of Rust and Forma's 506 adapter lines.
These are physical line counts. No scaffolding earns port credit.

The public harvest uses the test sources at the pin and stores ordered
[SHA-256 pairs](oracle/calls.tsv) for 169 observations. The harness
retains the actual inputs and results as capture-stock.jsonl,
capture-linked.jsonl and capture-owner.jsonl in scratch. It checks all
three streams byte for byte. Publication calls record the exit code. The extra
resident loop also measures the three development markers and captures
the release pages. It allows observation past the first failed fixture.
The primary runs use the original assertions throughout.

The extended link uses the original vendor/forma snapshot with
[the current edit modules](oracle/forma-edit) applied in Forma's
JOIN.txt order. The archived Forma sources have a .src suffix so the lead's web
assembler will not scan their private imports as web imports. The
extended link compares every source byte with the Forma group before
assembling it. The [evidence](evidence.json) contains separate counts
for the standalone, lead-joined and Rust-facing modules. Only the
standalone module has three-arm differential tests. The full public
driver runs on native code.
