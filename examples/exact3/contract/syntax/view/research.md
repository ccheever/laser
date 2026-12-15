# Contract syntax view experiment

## Results

The current join verified 3,138 of 5,117 check sites with Lean. Runtime
checks remain at 1,979 sites. The 21,326 returning raw inputs matched,
including a CST comparison on 447. Three-arm parity passed 3,906 tests.
Wasm passed 224 suffixes and 3,886 parser calls. The nine modules were
bypassed for all 167 syntax tests and the dependent validate test. Eighteen
other inputs have no reference answer and are listed separately below.
See [evidence.json](evidence.json) for the recorded pins, commands, counts
and output hashes.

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

The harness adds 447 examples and seeded variations, comparing both raw
parser and CST output, plus 7,755 prefix and substitution cases. It
compares entire Debug renderings in order, including diagnostic IDs,
messages, locations, name tables and partial files. It does not normalize
positions or sort lists. The Span Debug projection omits its internal
expression occurrence ID. The harness is sensitive to pinned Debug
formatting and is not a stable file serialization.

For private observations a second scratch crate logs production exits
without altering the Rust bodies or answers. Its public output must also
match stock. The 1,430 direct comparisons check the opening position,
final position, success or diagnostic ID and message within the same raw
or CST invocation. An element may hand off to the finalizer and then fail
the heading check. The exit comparison follows that handoff. A failed
child can also terminate its enclosing call before K resumes.

The 3,886 K transactions preserve the inbound child data and outbound
frame, progress, rows, output bytes and intervals. These are frozen K
regression vectors backed by independent Rust results at the boundaries.
Rust has no equivalent private phase numbering. The full raw corpus is
compared natively. Three-arm replay and Wasm cover every captured
transaction in the focused cases plus the extent projection. The harness
also tests invalid UTF-8, insufficient capacity, retry, the depth boundary,
lookahead and missing progress. `oracle/focus.py` retains reachable
definitions from the production join for the parity builds.

## Findings and limits

Of the 7,755 additional cases, 7,737 have Rust answers. On the other 18,
the cursor repeatedly offers an unexpected closing brace to the same
literal parser. The first unbounded trial was stopped after exceeding
13 GiB RSS. A bounded rerun on `decoration X` followed by an indented
closing brace in front of `="x"` failed with `memory allocation of
100663296 bytes failed` under a 96 MiB address-space limit. Seventeen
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
context in the mutation subset. No survivor is waived.

`kmutate` uses seed 1139 and one sampled fault per production file. The
separate operation sweep chooses one branch per operation, using the
reserved final scratch word to enable just that fault for each request.
The comparison masks that selector by restoring zero before testing the
output. A standalone extent mutation accepts a newline as a real token.
These are sampled checks. No exhaustive mutation or arbitrary-input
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
The adapter also reserves fresh scratch per outstanding production and
rechecks text on resume. Reusing these buffers and validating immutable
text once under the future document owner would merit measurement.
