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

## Unavailable providers

The five small consumers in examples/exact3/contract/cli/forma_edit/repro
test the public names against the merged production sets. Run python3 -B
repro/providers.py from forma_edit. The syntax group's join selected 152
files. Session publishes a request for compilation. The driver that
would answer it and the complete params_of loader are still absent.
All five imports produced LSR0203. See repro/providers.json. These are
missing dependencies. The compiler behaved correctly.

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
| forma_rows.rs | 30–48, 78–84, 99–155, 159–192, 198–252, 255–304 | 222/304 (73.0%) | Written and implicit Contract attributes with expression spans and their lowered style IDs. See parse.lsrk. The top-level parser calls are 199 and 261. |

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

The host pins immutable fields, cache buffers, typed payloads, loaded
files and design metadata. It still discovers packages, interprets
manifest JSON, performs I/O, formats some diagnostics and publishes the
transaction. The K retained-snapshot operation requests metadata and
validates prior completions. No complete shared-store root is published.

## Representation limits

The K ABI uses u32 lengths. Rust strings or projections beyond that range
cannot make a single round trip. Fallible packet writers check limits,
allocation and negative statuses. Infallible private callers rely on
well-formed projections and sufficient storage. The u32 limit tests
exercise the arithmetic and failure paths without a 4 GiB allocation.

## Package and test gate

The unmodified package and dependent command returns 101. The stock
notes app used 34,200,527 instructions against a ceiling of 33,762,858.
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

| Test file | Coverage held below full replay |
|---|---:|
| forma_rows_bound.rs | 474/474 |
| forma_rows_check.rs | 1,130/1,130 |
| forma_rows_shorthand.rs | 130/130 |
| forma_rows_style.rs | 208/208 |
| forma_set_param.rs | 716/716 |


## Observed test calls

The combined adapter returned the same 37 probe answers as Rust. All
36 single-binding bypasses failed a test or changed an answer. In the
separate integration trace, 78 of 82 cases reached at least one K binding.

| Assigned tests | Passed | Observed K calls in this many cases |
|---|---:|---:|
| forma_rows_bound | 19/19 | 18 |
| forma_rows_check | 39/39 | 37 |
| forma_rows_shorthand | 5/5 | 5 |
| forma_rows_style | 7/7 | 7 |
| forma_set_param | 12/12 | 11 |

The four cases with no receipt exercised reused lowering, a worst-case
write budget, a reused row map and a direct app parameter build. Even
the two files with receipts in every case call the compiler directly.
The planner received 317 successful calls from 76 cases. The assigned
cases also reached operation processing and metadata queries. The
individual row-edit bindings were exercised by differential probes only. No test file claims full replay.
See oracle/trace.json for each case and symbol.
