# Contract syntax view experiment

## Results

Compiler `335a4d45` (update 6) and Rust `1.100.1`, Linux x86-64. Lean
approved 3,837 of 6,026 check sites on both the single-file join and the
two-module graph, leaving 2,189 runtime checks. All 502 seeded cases (raw
parser and CST), 13,142 harvested inputs and 8,644 prefix and substitution
answers matched Rust. Three-arm parity passed 7,481 tests, including 2,882
replays of steps K refused for short scratch. Each Wasm build passed 224
suffixes and 4,348 parser calls. The adapter replaced the nine modules for
all 167 syntax tests and the dependent validate test. Nineteen other inputs
stall stock Rust and have no reference answer; they are listed below.
See [evidence.json](evidence.json) for the recorded pins, commands, counts
and output hashes, and [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for what
changed after the independent audit.

The generator compared one million documents reaching all 30 operations
and another million mixed raw inputs. Rust returned errors on 466,955
and 787,626 respectively. Both parsers also agreed on one million mixed
CST results, one million lookahead and extent tuples and one million byte
checks, including 677,851 invalid UTF-8 inputs. All 34 skipped calls
changed a result.

Every check refuses a seeded fault set: 30 operation mutations, one extent
mutation, the auditor's two (M4 and M5), the 54 faults a 760-fault
`kmutate` sweep once accepted, and one sampled `kmutate` fault per
implementation file. Seven accepted faults leave the program unchanged and
are listed with reasons in [mutation-survivors.tsv](mutation-survivors.tsv).

The size vector (`oracle/scale.rs`) parses five documents with K and
stock Rust in one process. K took 12.3 ms for 5,000 flat
nodes (Rust 3.74 ms) and a 6.72 MB live heap peak for a 1 MiB string at
depth 250 (Rust the same). The audit had measured 18 s
for 5,000 flat nodes and 2.15 GB at depth 250.

## Scope and ownership

The nine parser files span 2,234 physical lines at the pin. The K join
contains the production logic for the nine modules. An operation has one
live continuation, word-sized local handles and caller-backed storage.
Only the sibling parser owners may finish a child or publish partial
document results. Their Rust implementations run in this group's adapter.
The generated library needs neither a Rust source tree nor an external
library. The exact-motion crate is linked by the Rust harness through
contract-syntax, with no calls from these nine modules. The group uses
the lead's vendored base helpers. All comparisons retain the reference.

`cs_view_step` is the grammar driver. It selects child requests, handles
completion, diagnoses bad tokens and emits ordered row and CST changes.
The adapter supplies typed child results, constructors and writes to the
Rust document. The test cache holds one immutable packed token stream per
parser, including template parsers. Production integration will need one
document owner across parser groups. This experiment does not replace the
crate-wide expression parser or supply that final document pipeline.

A few choices were important for matching the Rust behavior.

* The views and indented functions can call themselves indirectly. The
  function-body reducer keeps pending let and ternary frames in rows. The
  view driver records the additional depth of each `elif` and restores the
  parent depth after the child returns. A nested failure publishes no
  partial node. A closing arm requests the same extent as its enclosing
  chain.
* Selector triples preserve the input offset bits. Parameter pairs hold
  the name and optional type-child ID. Computed and literal row requests
  keep their distinct newline rules. Both callers of the private
  `parse_one_style_row` in Rust pass true, so that path is specialized to
  dynamic rows. Constant lines go to the sibling literal parser.
* Slashdash isolates the parser's side tables. Local collections captured
  by a Rust closure can still change. For example, a disabled chrome
  assignment can affect a later field, whereas a disabled style row goes
  to a temporary collection.
* API groups collect all endpoint and shared rows before lowering. A
  later URL changes paths declared earlier. The body-omission rule checks
  the base at the time of the declaration. Shared headers can repeat.
  A non-GET verb synthesizes a method and shadows the shared method.
  Query lowering issues ordered filter, sortBy and slice constructions.
* Literal rows must advance in indented blocks. The sibling cursor permits
  a closing brace to terminate a line without consuming that brace. This
  matters for the stock failures below.

## Oracle

The lead's capture step records calls to the lexer boundaries made by
the unmodified syntax tests. There were 159,284 calls from 162 producers,
13,142 distinct inputs. Some tests exercise helpers without lexing.
The unmodified release rlib supplies the answers. The comparison driver
parses those source bytes and source IDs at the public raw parser's
default origin. The original origin-sensitive calls still run in Cargo.
The extent projection finds 54,100 usable end spans on successful parses
and reduces these to 224 distinct token-kind suffixes. It tests where the
backward search stops. The complete file comparisons check the publication
sites and keys.

The harness adds 502 examples and seeded variations, comparing both raw
parser and CST output, plus 8,663 prefix and substitution cases. It
compares entire Debug renderings in order, including diagnostic IDs,
messages, locations, name tables and partial files. It does not normalize
positions or sort lists. The Span Debug projection omits its internal
expression occurrence ID. The harness is sensitive to pinned Debug
formatting and is not a stable file serialization.

For private observations a second scratch crate logs production exits
without altering the Rust bodies or answers. Its public output must also
match stock. The 1,594 direct comparisons check the opening position,
final position, success or diagnostic ID and message within the same raw
or CST invocation. An element may hand off to the finalizer and then fail
the heading check. The exit comparison follows that handoff. A failed
child can also terminate its enclosing call before K resumes.

The 4,348 K transactions preserve the inbound child data and outbound
frame, progress, rows, output bytes and intervals. These are frozen K
regression vectors backed by independent Rust results at the boundaries.
Rust has no equivalent private phase numbering. The full raw corpus is
compared natively. Three-arm replay and Wasm cover every captured
transaction in the focused cases plus the extent projection, and every
step K refused for short scratch on the way (2,882, `oracle/refusals.zlib`)
with the lengths it was given. The harness
also tests invalid UTF-8, insufficient capacity, retry, the depth boundary,
lookahead and missing progress. `oracle/focus.py` retains reachable
definitions from the production join for the parity builds.

## Audit method

The group has 2,013 physical lines in the 19 production sources listed in
`sources.txt`. The adapter has 1,705 lines including tracing, installation
and audit controls. Other harness code and private tests total 2,113 lines.
These are `wc -l` counts excluding raw data, shared code and generated
outputs. Each of the nine coverage rows corresponds to a source file.
The parse_cases group owns the Rust tests.

Cargo supplies the current rlib paths through the JSON artifact stream.
The stock parser, observer and adapter have separate crate names. The
first supplies public results. The observer adds access to three private
operations and records exits. The adapter replaces the nine source
bodies, retains sibling calls and converts child handles back to Rust
types. It contains no serde parser. Only the differential build enables
a thread-local operation mask and fault selector.

The generator uses seed 1139. One document per ordinal combines all
thirty productions. A second varies grammar, punctuation, nesting,
Unicode, control characters and line endings, including invalid forms.
A separate token stream checks both lookaheads and the extent at a
varying cursor. The byte stream reaches the UTF-8 guard with a valid
EOF row and an invalid opcode. Malformed strings must fail before
opcode dispatch. Valid strings must reach dispatch. Rust's public
parser takes `&str`, so the byte reference is `std::str::from_utf8`.
A failing comparison prints the input and ordinal. Sources from the
fixed corpus also exercise the fault selector. Each suppression must
eliminate the relevant runtime call and change an answer.

The replay checks 145 output buffers, 39 event buffers and 19 row
reservations at exact capacity and one unit short. The first run exposed
inconsistent treatment of event exhaustion in preview and match. All
event writers now propagate the shared cursor's `CS_STACK_FULL`.
Byte writes return `CS_TEXT_FULL`. These errors cancel the frame.
The focused cases exercise 27 diagnostic codes and the separate depth
test checks status 421. Status 428 is reserved. The only Rust branch
that could emit it requires `parse_one_style_row(owner, false)`, and both
call sites pass true.

The first archive check exhausted the unchanged 2 MiB stack at 254
nested matches in `tests/extents.rs`. The checked adapter had retained
large expression, arm and node temporaries across recursive calls. Those
child results now live in a boxed accumulator. Separate helper frames
read the subject and publish the finished node. The same four extent
tests passed with the original limit.

## Findings and limits

Of the 8,663 additional cases, 8,644 have Rust answers. On the other 19,
the cursor repeatedly offers an unexpected closing brace to the same
literal parser. The first unbounded trial was stopped after exceeding
13 GiB RSS. A bounded rerun on `decoration X` followed by an indented
closing brace in front of `="x"` failed with `memory allocation of
100663296 bytes failed` under a 96 MiB address-space limit. Eighteen
style cases exceeded the wall limit. Their inputs are frozen in
`oracle/nonprogress.json`. The checker subjects those inputs to separate
limits on each run. K returns `syntax-expected-newline` before issuing
another literal request. No Rust equality is claimed for them.

The first whole-join test attempt was interrupted before producing a
result. A separate six-line recursive example passed `laser test` but
failed the Wasm Lean gate with `Lean cannot check this recursive call.`
The native verifier aborted with `fatal runtime error: stack overflow,
aborting`. The lane blocker log has the reproducer. Explicit continuation
frames avoid this compiler path. Update 3 improved record imports. The
shared manifest and production join still follow the lead's frozen plan.
This group maintains no second copy of shared record declarations.

The first mutation sweep missed four changes. The extent helper passed
a fixed array's unused tail, hiding the cursor-at-end boundary. The import
fixture always supplied sufficient rows. The focused corpus lacked an
indented element attribute. The mutation subset conflated two API merges
with different local overrides. The fixes pass the exact extent slice,
test refusal and retry, add attribute continuations and preserve endpoint
context in the mutation subset.

After the audit, `kmutate` ran at its default of 40 faults on each of the
19 K files (760 faults, seed 2026, `oracle/trial.py` as the command), and
55 survived. Building each survivor natively and comparing it with stock
Rust on every corpus sorted them: 16 differed on a fixed case the trial's
one-frame-per-transition selection had dropped; 17 differed only on a
harvested, edge or generated input; the rest needed a crafted case, a
K guard test on a branch Rust's caller never reaches, a replay of a
refused short loan, or were equivalent. Seventeen of the 55 were a child
call's failure check rewritten to `false` (see BLOCKERS.md, Friction).
`oracle/survivors.py` re-seeds all 54 non-equivalent faults in every check
after confirming that the trial passes on each unchanged file.

The per-check `kmutate` pass uses seed 1139 and one sampled fault per file. The
separate operation sweep chooses one branch per operation, using the
reserved final scratch word to enable just that fault for each request.
The comparison masks that selector by restoring zero before testing the
output. A standalone extent mutation accepts a newline as a real token.
Apart from the sweep these are sampled checks. No exhaustive mutation or arbitrary-input
equivalence claim follows. The tests exercise valid parser loans, plus
specific misuse cases. They do not validate arbitrary forged handles.

## Timing and memory

`./check.sh bench` alternates the order of nine pairs. Each arm performs
112,000 identical backward searches over the same token storage, checks
every answer and accumulates the same checksum. The reference loop uses
Rust's reverse position scan. K includes the generated ABI call. Both
borrow their inputs and allocate nothing in the search. The [raw pairs](oracle/bench.txt)
show substantial variation on the shared machine. Median elapsed time
was 4.68 ms for K and 1.01 ms for Rust. The paired process reported
2,540 KiB high-water RSS. A [repeat](oracle/bench-repeat.txt) after
the progress guard gave medians of 1.75 ms K and 1.09 ms Rust, with
2,552 KiB peak RSS. This measurement cannot separate language RSS
or establish whole-parser throughput. K was slower on this workload.
The [archive run](oracle/bench-audit.txt) without the Rust tree had
medians of 1.87 ms K and 1.36 ms Rust. Python's portable child resource
measurement reported 10,752 KiB peak RSS. The pre-exec process may
contribute to this high-water mark, so it cannot be compared directly
with the earlier Linux process measurements.
### Whole parser by size

The audit found that every loan received rows, events and output bytes
sized for the whole document and that K rechecked the whole text as UTF-8
on every step: 5,000 flat nodes took 18 s against Rust's 16 ms, and a
1 MiB string at depth 250 needed 2.15 GB. Loans now start empty and grow
when K names the next length; the owner validates the packed text once.
`oracle/scale.rs` runs in every check (best of seven rounds, a counting
allocator, K and Rust alternating in one process):

| Workload | Bytes | K ms | Rust ms | K/Rust | K peak MB | Rust peak MB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| flat500 | 9,913 | 1.21 | 0.40 | 3.0 | 0.65 | 0.57 |
| flat5000 | 103,913 | 12.32 | 3.74 | 3.3 | 8.21 | 7.48 |
| literal1 | 1,048,626 | 7.51 | 2.67 | 2.8 | 6.30 | 6.30 |
| literal250 | 1,114,611 | 8.32 | 3.00 | 2.8 | 6.72 | 6.72 |
| siblings250 | 1,106,413 | 6.51 | 2.59 | 2.5 | 6.66 | 6.66 |

The rule, named before measuring: K's allocation and peak may grow at
most fifteenfold for ten times the nodes and threefold from depth 1 to
250, and K's slowdown against Rust may grow at most fourfold. Both audited
defects, rebuilt into the adapter on every run, fail it. K is slower than
Rust on every workload here, so Rust stays the shipping parser. The
remaining cost has not been separated into boundary, copying of child
results through the adapter and K's own grammar work; that is the next
measurement for an optimization pass.
