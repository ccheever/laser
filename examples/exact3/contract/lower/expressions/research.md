# Command ordering

The oracle parses the keyed reveal cases from llp1245_regressions and probes
each command family with missing, repeated, reordered and seeded keys. It
identifies the Rust output by reference equality within each call. K receives
explicit outer and inner IDs. The first named match wins, while reload and
popover retain the raw first argument. K borrows checked storage and preflights
capacity before writing. The destination and text remain with the caller.
No publication is possible on error. The test reruns each nonempty case with
one slot missing before the exact fit. An order swap failed the parity run.
The scope of this measurement excludes expression evaluation and plan encoding.

## Baseline and shapes

The seven alternating pairs in oracle/baseline.csv measure 100,000 playSound
calls with duplicate gain, five other fields, and complete result comparison
per process. K includes packing the borrowed arguments and rebuilding the
Rust result. Peak RSS covers the whole child. The bridge is substantially
slower here. This single workload does not establish shipping parity.
The declaration pass calls the caller's ty_id service in authored order.
The private reference module is compiled unchanged against a recorder at
that boundary. The external Rust tests exercise the actual type interner.

## Bytecode

The checked tree is a postorder projection. A smaller child ID ensures
that the explicit frame walk terminates even for an invalid cycle. A body
owns the Plan assembler, label and patch arenas. It copies bytes only after
finish and capacity checks. The assertion and route fixtures compare the
entire body including final Return and absolute jump targets. Each is
also replayed one byte short. The input string IDs for these comparisons
come from the Rust builder. The separate evaluation cursor preserves ordered
errors and suppresses the RHS after a failed LHS. A complete K entry job
still needs the type and string interners, shared expression expansion and
locale baking. The adapter exercises the crate tests in a disposable copy.
The first run with shape and command substitution passed 205 ordinary tests,
25 exact-core-eval tests and 3 width tests. Only shape registration ran in
the last group, so the width ledger remained open.

## What the tests establish

The ordinary lowering tests alone missed both evaluator cursors. A separate
Cargo example invokes the real public evaluation APIs in the adapted
workspace and compares the harvested output. The stock harvest compiles
the private shape source against a recorder. The adapted capture invokes
the K schedule through the same recorder. The stock Plan assembler also
supplies reference bytes for private checked rows where no source context
is available. These synthetic rows test instruction order and operands,
not type checking. The action, function, route, assertion and constant
fixtures additionally start with source text and the pinned front end.
Only four reveal inputs are extracted from a repository regression test.
The harness does not extract every fixture of the surrounding crate.

The value generator uses seed 1243. One eighth of its inputs enumerate
all tag bytes with varying suffixes. The others nest scalar, option,
record and list encodings and vary truncation, byte corruption, trailing
data and depth. Unmodified Plan accepted 399,236 and refused 600,764.
On accepted inputs the comparison covers each operation, raw numeric
bits and concatenated text. On refusal it compares the Rust debug text
including counts and lengths. The generated comparison uses the native
release ABI. The smaller committed set also runs in the sanitizer,
interpreter and Wasm. Validated static references retain one cache entry
per declared name. No type ID enters the K cache before publication.

The command workload includes Vec allocation, projection to explicit
indices, UTF-8 range checks, ABI crossing and reconstruction of borrowed
references. Median elapsed time in the first seven pairs was 4.71 ms for
Rust and 63.07 ms for K per 100,000 calls. Median process peak RSS was
2,228,224 and 2,441,216 bytes respectively. In the final rerun recorded
in oracle/bench-current.csv the respective medians were 6.25 and 91.71
ms, and 2,211,840 and 2,457,600 bytes. Other builds were running on this
shared machine. The result measures a bridge with packing on each call,
and cannot predict the performance of a K caller retaining its rows.

## Dependencies and limitations

The unchanged Plan files in vendor/plan are from the lead's Plan snapshot.
The type algebra and collection files are copied from the contract types
port. The base snapshot is supplied by the lead. For picture validation
the K pass uses base_map_bytes and its own last-attribute selection.
The group-local postorder projection, request cursors and checked row
conversions stand in for live job services. No host string or number
formatter has been substituted for expression templates. Template
compilation remains in the unported visitor.

A marker written after each ABI call permits the adapter probe to detect
a skipped call even when the selected fixture has the same final output.
The recorded answers_changed field distinguishes these cases. A marker
alone is weaker than an observed result change. The three operand tests
exercise the original generated wide programs. The first refusal belongs
to the type checker, the second to the expression operand check and the
last to foundation's local cursor. They share a single sequential run.
None of their Rust test bodies is translated or edited.

## Misses found while widening

* The first adapter that reached width tests gave only a shape trace.
  Substitution now reaches ct_collections_shape, cl_expr_field_operand
  and cl_next_local. A later run failed its trace assertion because the
  binding instrumentation matched only the cl_ prefix. The collector now
  also recognizes that explicit type-checker entry.
* An in-flight fixture update produced `AssertionError: adapted harvest differs`.
  Both files for that run were identical. The adapter now compares with
  the stock harvest from the same invocation, after it matches the
  committed vectors. A subsequent unmatched adapter revision gave
  `AssertionError: {'cl_expr_code'}`. The closed evaluator now directly
  consumes the assembled bytes. The Plan projection initially failed
  with `error: missing documentation for a method`. The adapter documents
  the byte interning method.
* Early mutation output included `SURVIVED static_data.lsrk:63
  ops.len-pos<2 -> false`. An empty record with one spare word now tests
  that boundary. Other misses included an invalid shape range, inactive
  ID payloads, assignment, a missing derive load, the cross-carrier
  conversion, let cleanup and the first statement tag. The last one was
  `SURVIVED stmts.lsrk:34 < -> <=`. Exercise both a standalone let
  and a block that releases it. The latest checks include this mutation
  as a separate targeted fault as well as the deterministic sample.
* An assertion retry test initially failed to build with
  `[LSR0002] expected binding name; found \`out\``. The local now uses
  the name items. The test retries a short result buffer, commits the
  same pending left code and rejects duplicate completion.

The mutation sample is four faults per implementation file. This is not
an exhaustive search. A compiler refusal, a trap or a parity failure can
reject a kmutate sample. The additional targeted replacements require
a reported failing K test. An accepted mutation is never silently counted
as a refusal. See BLOCKERS.md for the build issues and remaining ownership
gaps.

## Inventory validation

The lead's inventory normalizes trailing newlines when merging ledgers.
This group retains the brief's 2,942 physical lines. The aggregate counts
2,949 split segments. The stock oracle's tab-separated records deliberately
use an empty last column for empty text or an empty result. Consequently
`git diff --check` against the integration branch reports ten
`trailing whitespace` entries in oracle/vectors.tsv. Removing those
delimiters drops fields. The check is clean outside the vector file.
