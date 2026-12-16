# Forma edits

## Friction

A K test as small as `pub fn test_cli_fe_ok() -> bool:` followed by an
indented `return true` links via ld64.lld. Literal replay initially failed
before tests ran on this host. The linker printed
`ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libSystem.tbd: malformed file`
and `error: unknown target` on `arm64e.x1-macos`. Selecting the installed
26 SDK for laser test fixed the issue. A driver that allowed the native
linker or detected compatible SDKs would let the same K run directly.

The first parameter editor produced
`Lean certify gate failed on `forma_edit` (242 residual site(s)): cli_param_change (function 52) failed Lean cutpoint check`.
K used a counted line loop with breaks and two padding loops over a mutable
indent. I used a while loop and a separate checked spaces writer instead.
I wanted the diagnostic to identify the cutpoint in the function. This
was resolved. No proof bypass or compiler change.

The selection writer tried to choose the target kind with
    var kind=b"style"
    if component: kind=b"component"
The compiler reported "LSR1013 derived slice/view kind must be a
non-rebindable let binding" and "cannot rebind slice/view kind (prevents
stack-view escape, LLP 0017.000 §1.1–1.2)". Both arms now call a helper
with a literal. Choosing between two static byte literals in an expression
would avoid the extra function.

The monolithic cli_fe_graph failed Lean cutpoint checking. Moving
source ingestion, package ingestion and approval into three functions
preserved the range checks and the complete linked build passed. A
diagnostic naming the affected loop would narrow this investigation.
A second build refused a custom Wasm stack size with cross-module
arena loans. Removing that option was sufficient on this compiler.
A native import through a symlink also failed sibling validation. The
stager now places hard links in scratch without writing through them.

A second parameter cutpoint failure followed the shared attribute
import. The original cli_fe_param_line loop called cli_attribute_insert
and then emitted the sorted list in the same function. The release
build reported 752 residual sites and rejected cli_fe_param_line and
three callers. Moving the insertion loop into cli_fe_param_attrs passed
the Lean gate. A diagnostic identifying the rejected loop and carry
values would help keep the two traversals together.

The first in-place Unix path normalizer used nested cursor loops. Lean
reported "cli_fe_path_key (function 0) failed Lean cutpoint check".
A counted loop carrying the component-start flag now verifies with
the remaining range checks enabled. The first failure identified the
function but did not identify which nested back edge needed changing.

## Unavailable providers

Run python3 -B repro/providers.py from forma_edit. The published
syntax join stops at inline/outlets.lsrk:175 with an unresolved
cs_norm_row7 call. The source scan finds no cs_parse entry. The
zero-argument cs_format returns an initial request number. It needs
a host to supply parsing and formatting completions. The driver's
cli_compile_path_all now imports successfully and returns a
CliCompileCall. The producer stages still need a loaded app and a
complete build. cli_source_graph and cli_params_of report LSR0203.
See repro/providers.json for the results and the entry signatures.

The lead's lower_snapshot.py --check expects more files than the CLI
snapshot contains. During lookup of a staged module Python reports
"ValueError: not enough values to unpack (expected 1, got 0)".
The new lower/shared/cli_result.lsrk and cli_sites.lsrk do not exist
in the CLI snapshot. The group imports the published rows and params
modules directly. All eight tests of those two modules passed.

These ranges identify functions that still require a provider. A line is counted below when it belongs to a function that cannot be
replaced end to end without the stated provider. The ranges include
signatures and comments within the function, with each line counted once.
They measure the affected portion of the file. Some statements within
these functions already execute in K.

| Assigned source | Affected lines | Share | Required capability and reproducer |
|---|---|---:|---|
| forma_contract.rs | 75–114, 357–371, 374–536, 540–571, 579–732, 771–791 | 425/812 (52.3%) | A compile session that can validate edited sources against a loaded app before publishing. See session.lsrk. Its prerequisites include graph.lsrk, parse.lsrk and format.lsrk. |
| forma_history.rs | 87–109, 163–190, 220–319, 408–426, 432–578, 580–597, 601–712 | 447/712 (62.8%) | A complete Contract syntax tree for each version, including expression spans and retained code outside styles. See parse.lsrk. |
| forma_ops.rs | 131–136, 145–226, 232–315 | 172/372 (46.2%) | Loaded app declarations and folded values with package ownership, ranges and diagnostic origins. See params.lsrk. |
| forma_param_lines.rs | 103–110, 113–129, 132–175, 178–219 | 111/219 (50.7%) | Contract parser returning component and parameter spans or its exact syntax failure. See parse.lsrk. The two actual parse calls are 133 and 179. |
| forma_rows.rs | 30–48, 78–84, 99–155, 159–192, 198–252, 255–304 | 222/304 (73.0%) | Written and implicit Contract attributes with expression spans and a checked layout predicate. K expands physical style IDs. See parse.lsrk. The top-level parser calls are 199 and 261. |

The design grammar and the component grammar use different providers.
K now holds the edit layouts, filtered source graph, overlay selection,
diagnostic batch, retention decisions and app-parameter handles. It
uses the lowerer for resolution, spelling lookup and fold selection.
Completing the same functions still requires Contract syntax, formatting,
checked types, lowering, the loaded packages and icon homes, and the
compiler that accepts an overlay and returns a plan or ordered errors.
The compiler reports the primary source to the bridge after resolving
its private source IDs. K cannot borrow the full source table across
that call. NOTES.md describes the exact missing loans for each row.

K now computes first and last occurrences, keyed membership and Unix
path identity using the base table. The session resolver still takes
a BTreeMap of the selected PathBuf and Arc values. The host pins
immutable fields, cache buffers, typed payloads, loaded
files and design metadata. It still discovers packages, decodes
manifest JSON, performs I/O, formats some diagnostics and publishes the
transaction. The K retained-snapshot operation requests metadata and
validates prior completions. No complete shared-store root is published.

## Representation limits

The K ABI uses u32 lengths. Rust strings or projections beyond that range
cannot make a single round trip. Fallible packet writers check limits,
allocation and negative statuses. Infallible private callers rely on
well-formed projections and sufficient storage. The u32 limit tests
exercise the arithmetic and failure paths without a 4 GiB allocation.
The new table accepts byte offsets within one u32 loan. Combining
keys into a single projection still requires representable offsets
and enough backing. The planner's chunked path comparison does not
remove that limit from session, graph or token projections.

## Package and test gate

The unmodified package and dependent command returns 101. The stock
notes app used 33,831,576 instructions against a ceiling of 33,762,858.
The group-linked run used 35,035,236 instructions, 3.6% more than stock.
The integration test process reported "fatal runtime error: stack
overflow, aborting". Other failures include a shop module syntax error
and page plan hash mismatches. See evidence.json for named failures
and assertion excerpts. The separate stock Forma run had 409 passes
and two failures in grouped SVG-only icon handling and the missing-token
diagnostic. These tests must pass for rung 3.

All five assigned test files need the complete app build and CLI path.
The five modules in this group are private to main.rs. A library-only
call from the tests or exact-agent-mcp cannot prove they ran. The
session.lsrk and graph.lsrk consumers illustrate the missing dependency.
The integration gate affects every line of the assigned tests for
coverage purposes. No line is ported as test source.

| Test file | Lines held | Capability required | Reproducer |
|---|---:|---|---|
| forma_rows_check.rs | 1,130/1,130 | Evaluate reached rows against a folded design, including lazy before judgements | rows.lsrk |
| forma_set_param.rs | 716/716 | Load parameter declarations and values with checked package ownership | params.lsrk |
| forma_rows_bound.rs | 474/474 | Complete a session build with typed bounds and diagnostic origins | session.lsrk |
| forma_rows_style.rs | 208/208 | Compile the edited style overlay and return a checked plan | session.lsrk |
| forma_rows_shorthand.rs | 130/130 | Format the rewritten shorthand against the parsed syntax tree | format.lsrk |

Each reproducer lives under repro/. The direct budget fixture starts
with 102 unevaluated rows. cl_rows_request asks for their judgements
and requests the prior design only after a failure. cl_rows_check
takes those judgements as inputs. The small probe passed all three
arms with supplied verdicts. The lowerer still has to produce them.

## Observed test calls

The combined adapter matched all 88 stock answers. Each of 54
binding skips and 54 post-call replacements changed an answer or
failed a test. In the isolated integration trace 81 of 82 cases
reached cli_fe_keys and at least one other K binding.

| Assigned tests | Passed | Observed K calls in this many cases |
|---|---:|---:|
| forma_rows_bound | 19/19 | 19 |
| forma_rows_check | 39/39 | 38 |
| forma_rows_shorthand | 5/5 | 5 |
| forma_rows_style | 7/7 | 7 |
| forma_set_param | 12/12 | 12 |

One case called the lowerer directly and recorded no K call.

* `forma_rows_check::a_worst_case_write_is_checked_within_the_budget`

The isolated trace establishes which operations ran in each case. The complete compiler, formatter and transaction remain
outside the K adapter. No integration file claims full replay.
See oracle/trace.json for the exact per-test counts.
