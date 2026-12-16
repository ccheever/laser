# Merged File normalization

The measured unit is the three normalize_vnext source files in
[coverage.csv](coverage.csv). The parser, scope pass and inliner have
separate owners. The syntax root contributes the shared document
schema, checked tree stores, pattern binding lookup and walk range
length. This pass consumes the merged tree directly. It does not need
a callback into scope or exact-motion.

## Representation and ownership

Rust owns the input tree in the oracle. K reads the same postorder
tree into a word arena, resolves references through schema metadata
and leaves scalar payloads intact. Offset zero is absent. Each work
object has a kind, variant, length, capacity and data offset. K grows
lists geometrically and drops all temporaries at the generation
boundary. The caller supplies storage. Exhaustion poisons the cursor
and cancels publication. A Rust syntax error can occur after earlier
edits to the File. K emits those edits and the diagnostic together.

Explicit work frames handle expression, statement and view traversal.
Scoped name stacks track lexical shadowing. Ordered name lists and
forward or reverse searches reproduce the Rust map ordering and
duplicate handling required by each operation. The local helpers in
objects.lsrk and inheritance.lsrk provide these operations, decimal
message formatting, list splicing and byte-string construction.
There is no general Rust collection or string implementation behind
them. The root supplies the vendored base snapshot to the joined build.
No platform math library is needed. The grid predicate compares bits
against the exact integers 1 through 64. Expression equality treats
signed zeros as equal and NaNs as unequal. Transport copies raw bits.

The normalizer calls inline/routes::normalize_stack_splits even when
its fast path skips view lowering. The inline group had no published
implementation at this integration point. The local K equivalent is
splits.lsrk. It covers the root and nested navigation shapes, including
modal and inspector transitions. The lead can consolidate this helper
with the inline group. No other lane's coverage is claimed.

## Collecting the oracle

I first tried harvesting parser source text. Ten lexical refusals
showed why that boundary is insufficient. A declaration loop can call
normalization before the lexer rejects the outer parse. The harness
now inserts only an input recorder at the normalization entry of a
scratch copy. It runs the original syntax tests, sorts packed inputs
and removes byte-identical duplicates. The answer process links a
separate optimized build of the unmodified pinned crate. It normalizes
each input and records the result, including edits on error. Production
K builds without this tree or any generated Rust code.

The 9,974 calls produced 3,927 distinct projected trees. The other
215 inputs exercise app selection, resource inference, Unicode,
vocabulary and shape resolution, style cycles and depth, reduced
motion, conditional looks, binds, fragment substitution, section and
grid errors, stack splits and outcome rewriting. The deterministic
generator starts at 0x5eeda11. The mixed corpus has 359 changed packed
answers, including 90 diagnostics. Different cases can become identical
after a projection. Test counts and vector counts measure different
things.

Each oracle/vectors.xz record is length-prefixed with a little-endian
u32. The record starts with the expected root and optional error row,
then five input and five output lengths in elements. The following
arrays are row words, u64 cells, range words, edge IDs and bytes for
input then output. The root is the last input row. The harness checks
every rebuilt record and its SHA-256, then tests exact lengths and
contents, including order and spans. For unchanged answers, K test
literals use the input bytes twice. No expected values are computed
by the K under test.

## Limits of this evidence

The public answer process cannot reconstruct the private occurrence
ID of a Span and projects it away in both inputs and answers.
The integrated adapter preserves it. NameSpans data outside vNext
passes around the adapter unchanged. The stock tests exercise the
resulting parser and the dependent's allowlist regression calls parse
and expansion. A separate probe exercises the entire differential set
through the adapter and must fail if the entry is bypassed. The probe
is excluded from the count of unmodified tests. Other syntax groups'
Rust bodies stay available to the tests. This is a replacement of
the normalization module only.

No test proves arbitrary malformed wire data safe. The entry requires
a checked source tree with distinct mutable occurrences. Like the
Rust version it can generate a large expansion. Scratch and destination
slices are bounded by the caller and every retry starts at the input.
The extra K test covers exact and one-short loans for a successful
edit and a diagnostic, an invalid root, a poisoned child copy, zero
and one word of scratch and successful retries.

## Cost observations

The original emitter kept a work slice in the frame that edited its
backing array on the next loop iteration. Pilot was still running the
first four cases after eleven minutes. I stopped that sweep and moved
the read to a short-lived function in document.lsrk. The same four
cases passed in 40.93 seconds. The final sweep starts over with that
implementation. Splitting fixtures into batches also bounds native
stack use. The harness raises the stack limit for the large fixed
arrays used by tests.

[Raw paired samples](oracle/bench.txt) are from ./check.sh bench.
The workload is the last seeded outcomes tree. Each arm clones,
normalizes, compares and drops 100 trees, with alternating order.
The K arm includes Rust conversion and caller storage. The median of
seven samples was 2.674 ms for Rust and 18.169 ms for K per hundred,
about 6.8 times as long with this adapter. Both separate processes
reported a high water mark of 8,073,216 bytes. This includes process
startup and cannot resolve the difference in per-call allocations.
K used 79,720 scratch bytes on a 13,616-byte packed input. The test
adapter currently reserves substantial headroom and the K generation
copies even unchanged trees. These are potential improvements.

## Earlier differences and refusals

The first source recorder replayed 3,966 of 3,976 unique source
strings. The tree recorder replaced it to cover all calls. The initial
partial pass disagreed on 156 trees. Implementing source and vocabulary
resolution and inheritance brought the result to
`cases 3927 changed 156 errors 0 mismatches 27`. The remaining passes
and constructed cases gave 4,093 agreements. The first extension added 19
route, vocabulary, fragment and scope cases. The archive audit added
eight inputs with competing errors and four depth and span cases.

An early mutation run shared a file being regenerated and stopped with
`the command does not pass on the unchanged copy (exit 1 after 9 s); nothing was seeded`.
The repeat used a frozen input file. Before the new cases the sample
caught 22 of 28 faults. The rerun caught 27, including all changes
previously accepted in document, entry, vocab and splits. The section
tag change is equivalent on valid Expr rows. A separate hand edit
starting the column loop at zero also yielded
`4112 native replays passed`. Since zero is still the invalid sentinel,
the additional suite retains it as a control and tests moving the
lower bound to two. See [mutation-survivors.tsv](mutation-survivors.tsv).
The sample is bounded and does not establish exhaustive fault coverage.

## Earlier run on the revised emitter

The joined native and Wasm builds agree with the verification log on
3,252 Lean-approved sites out of 4,551. The focused ABI build reports
1,728 out of 1,982. Residual checks remain active. The native release
comparison, Wasm and the adapter each reproduced 4,112 answers.
The integrated scratch overlay passed 167 syntax tests and one
contract-validate regression. Four now-unused Rust functions in
inline/routes.rs produce dead-code warnings because the replacement
runs the local K version. The intentional early-return control failed
with `normalization not observed` as required.

In addition to the per-file sample, eight targeted faults produced
mismatches at cases 76 and 73 for the grid endpoints, 97 and 98 for
inherited and active depth limits, 140 for the motion shape, 12 for
bind action naming, 147 for gate reuse and 85 for child substitution.
The unchanged control and the equivalent zero-sentinel edit agreed.
The group check records each first mismatch and every sampled fault.

All 21 laser test entries completed. Each arm passed 4,113 tests,
including the capacity and publication test. The evidence was assembled
from the check stages run in parallel scratch directories. The joined
source, focused source, 21 test inputs and complete binary loans were
checked for identity where shared. After the payload helper changed,
the full Laser sweep and the document mutation sample ran again.
The other 13 mutation reports used identical implementation text for
their files and identical vectors and checks. The group run does not
assign a review rung.

## Earlier archive audit

The checkout came from git archive at ade709ca63. The test process
received empty Cargo and Laser cache directories. The K-only build
used a second empty pair with RUST_TREE unset. The four syntax base
files passed the byte check against snapshot 007. The pinned compiler
came from K_PIN and the toolchain version from rustc at run time.

One seven-field constructor in objects.lsrk had no callers. Removing it
removed eight approved sites from each build. Lean now approves 3,244
of 4,543 joined sites and 1,720 of 1,974 focused sites with the same
residual counts. An instrumented copy of the focused translation unit
records every group function entry and every call site that constructs
a syntax error. Its replays compare the actual words with the unmodified
oracle. Missing visits fail the check. The uninstrumented library supplies
all other results.

The new fixed inputs give earlier and later failures the opportunity
to compete in a single document. These cover missing app roots,
forbidden reduced-motion host states, missing parent styles, resource
inference, missing fragment arguments, unknown styles, invalid grid
sizes and missing binding targets. Other inputs have nesting through
64 elements with control characters, UTF-8 and span coordinates
through u32::MAX. Arbitrary invalid byte strings are outside the File
interface. The Rust style lookups marked expect follow a successful
lookup or successful base resolution. The static-class unwrap is
guarded by is_some. No reachable Rust panic was found in the pass.

The K capacity test exercises null, undersized, exact and intermediate
scratch loans, roots at and above the live row count, a wrong-kind
root, roots near u32::MAX, and the precedence of short scratch and
length loans over invalid roots. An additional scratch-only native
experiment replayed every fixed input with 35 workspace sizes derived
from the actual cursor. All 144,340 calls either matched the expected
output or returned capacity refusal with untouched length words.
The harness checks arithmetic for workspace sizes through usize::MAX
without attempting oversized allocations.

One sampled fault in objects.lsrk line 57 rewrote the exclusive
range token to `..<=`. The compiler rejected it with
`expected exclusive upper bound '..<'` before the C replay could run.
A separate, well-formed fault changed the start of the same shift
loop from pos+1 to pos+2. The native replay reported `mismatch 28`.
The compiler rejection remains in the raw kmutate count.

The archive run matched 4,124 fixed answers on native and Wasm.
The 21 test files contained 4,125 passing tests per execution mode
and no fuel exhaustion. The extra test checks refusal and publication.
The instrumented replay reached 100 of 100 group functions and all
28 diagnostic call sites. At seed 1153499118 the native differential
matched 1,000,000 generated files, including 411,317 syntax errors.
Every input carries its ordinal in the component span. The generator
composes typed nodes, expressions, style references, resources,
fragments, nested bodies and bindings. It compares all published
words and diagnostic IDs, including the File on error.

I reran kmutate on every source because the shared vectors and limits
changed. The sample rejected 27 changes. One was the syntax rejection
above. I checked the remaining 26 with separate native compilations
and replays. All were rejected at run time, including both possible
sites of the ambiguous equality change on store.lsrk line 36. The
only accepted sample was the equivalent expression-tag guard.
The eight additional semantic faults and the zero-sentinel control
retained the earlier results.

The same archive passed the 167 unmodified syntax tests and the one
contract-validate regression. The dedicated adapter test matched all
4,124 fixed answers. Its negative control stopped with
`normalization not observed` when the replacement skipped K. The
archive's complete regular-file inventory and SHA-256 digests agreed
before and after running the checks. The host was Linux x86-64.
The scripts use portable Bash syntax and Cargo artifact paths.
The macOS arm64 path has not been executed in this lane.

## Independent audit follow-up

The independent review reproduced the original results and showed
that the old bypass test accepted the stock Rust normalization body.
A skipped call changed results, but stock Rust agreed with all the
expected answers. The revised check varies the linked K answer and
observes it through the public entry. Both stock Rust and an overlay
that calls K and discards its result fail the new assertion.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) gives the cases and checks.

The eighteen added files vary span line and column independently,
including the repeated empty-section case. The generator also varies
those fields. The old generator missed both changes. The new one
exposes both in its first 64 trees. The public differential still
projects private occurrence IDs away. The allocation boundary is
tested using arithmetic and a short workspace, without a document
requiring billions of words.

The mutation driver now gives kmutate a fast native comparison first.
It uses the first 200 inputs and every changed answer. Survivors
run the complete corpus. The check binds these results to the compiler
pin, K sources, scripts, vectors and generated loans. The raw sample
does not distinguish build errors from comparison failures. A refusal
count therefore does not imply that every faulty program compiled.
Focused retests require compilation and check each matching token if
the report omitted its column. They keep separate outcomes for a
false predicate and a K trap. Their keys hash the complete mutated
translation unit, test, runner and compiler pin.

Two loop changes exceeded the replay subprocess deadline. The first
kept walking a poisoned generation. A two-element source with a
40-word scratch loan makes the second work-item allocation fail
while one item remains. The other edit continued after an invalid
with-style property. A later sibling was appended to a rejected
view. The finite witnesses in progress.lsrk and progress_view.lsrk
failed on the respective changes. No timeout counts as a successful
test or as a mutation refusal.

The focused assertions cover work-object bounds and identity, short
emission buffers, page bindings, terminal metadata, routes and chrome,
the vocabulary walk, inheritance and style reachability, floating
point comparison, fragment copy semantics and list lowering. Some
check internal allocation and sharing invariants that ordinary
answer comparisons cannot observe. A future storage redesign should
review those assertions together with the affected K helpers.

The follow-up used a clean git archive of the base and syntax trees
at b0172debb1 with empty Cargo and Laser build caches. Every one of
its 1,322 file hashes was unchanged after the check. Lean approved
3,244 of 4,543 joined sites and 1,720 of 1,974 focused sites. The
instrumented replay reached all 100 functions and 28 diagnostic
sites. Each of the 22 batches completed across all three arms, with
4,158 tests per arm. Native, Wasm and the adapter matched all 4,142
fixed trees. The million generated trees included 413,448 diagnostics
and no mismatches. The separate K-only build and paired measurement
used archive 395b6ed791 with the same production sources and adapter.
