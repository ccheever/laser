# Formatting study

[observed] The first projection join verified 1,071 of 1,880 sites with
runtime checks on the rest. All 74 byte projection cases agreed across
the three arms. Reversing the prefix comparison failed the replay.
No end-to-end claim follows from single map projection. See evidence.json.
The harness takes the private Rust functions verbatim into a test binary
because the public crate exposes the final formatter only. Public calls
link against the untouched release crate. The adapter borrows the
normalization group's schema marshaller and the tree group's storage.
The printer needs no direct exact-motion operation.

[inferred] Use a rewrite workload with declarations, templates and comments
for the baseline. Alternate order, compare exact results first and report
raw elapsed samples per batch plus peak process memory. Include conversion
costs for each language. No timing threshold for this experiment.

[observed] The next join passed 96 cases including byte and boundary
comparisons of both conversion stages. The first bench build failed with
`E0425: cannot find function rewrite_legacy in this scope`. The extraction
now begins one function earlier. On the 1,112-byte workload, nine batches
of 200 calls had medians of 5.15 ms Rust and 8.19 ms K, including the K
adapter's buffer allocation. The combined process peaked at 2,392,064
bytes on macOS. These noisy samples do not isolate memory by language.
See oracle/bench.txt. The earlier 7.04 ms K figure used one sample. Sorting all nine gives the median above.

## Completed formatter slice

[observed] The harvest links the pinned release rlib. A copy of the Rust
fixture logs calls around its original assertions. All 27 case names
also occur in the unmodified integration run. The 599 records include
151 format calls, 8 canonical calls, 149 semantic comparisons, 119 lexer
calls, 49 parse calls, 11 token rewrites, 11 block rewrites and 74
projections. The 10 formatting errors retain id, message, line, column
and end column. The native probe checks all formatter results, including
repeated inputs. The private functions that expose the two logs are
compiled from the reference in scratch.

[observed] The standalone K replay deduplicates successful input documents.
It rebuilds CSTs from parser events, lays out 119 distinct inputs, checks
token preservation and compares both parsed roots against the harvested
boolean. It exercises lexer-only inputs and the lexer group's suffix
fixture. Parse results and caller errors are tested in the integration
run. A separate private test removes declaration extents on one side.
Only the K suite uses the modified loan.

[observed] A first layout run failed on test_cs_fmt_layout_293 on
native-o3, native-asan-ubsan and Pilot. The bytes were correct. The
original check had assumed that public parse always produced equal
metadata after formatting. It can retain margin spelling such as
`- 8` and `-8`, while parse_tokens in the formatter has different
metadata. Harvesting the actual semantic_eq result yielded 148 true
and one false. Both outcomes now have a differential check.

[observed] Early integration failures included `extern location for
format_ffi does not exist` after a rejected native build and E0599 for
the missing Wire implementation on (Span, Span). The check now requires
successful native output before running Cargo. The overlay marshals
pairs and private name maps. The first layout bypass passed the session
probe because it checked only the header. The probe now compares the
complete body. The tests were also rerun with a single K operation or
one public forwarding method skipped at a time.

[observed] The initial mutation sample accepted nine changes. Private
tests now cover right trimming of U+3000, empty indentation at exact
capacity, removal of declaration extents, the last comment's search
bound, parseId angles, the action argument cursor and diagnostic 22.
An intermediate run reported `the command does not pass on the unchanged
copy`. test_cs_fmt_layout_action had no byte offsets for either
parenthesis. Supplying the two offsets made it a valid input. Both
affected files were reswept. Sixteen of 18 changes are now refused.
The two equivalent changes are described in mutation-survivors.tsv.
The separate 15 targeted changes use independent copies of the mutated
call paths and require every negative test to fail on a completed run.

[observed] The native generator compares one million composed UTF-8
fragments, both rewrite outputs, both boundary logs and projected error
locations. Seed 0x534c415445 covers templates, line endings, indentation,
comments, empty parts, controls and unbalanced groups. Private K tests
exercise malformed UTF-8 and short workspace. These are fragment tests.
The million count does not apply to full parsed File sessions.

[observed] A second run of check.sh bench on the shared host had medians
of 13.75 ms for Rust and 17.35 ms for K per batch, with the same peak
RSS. See oracle/bench-recheck.txt for all samples. The variation between
runs is substantial. No performance threshold or isolated memory
attribution follows from this workload.

## Remaining uncertainty

[inferred] The API expects a validated tree and CST with matching token
loans. Malformed private handles and arbitrary cycles are outside the
parser contract. No claim about huge files near the u32 slice limit or
adversarial parse depth follows from this run. Buffer growth is capped
at the binding limit. A source that requires more than a u32 of rows
or token words would need a segmented store. The K comparison skips
source metadata in place, so future changes to field numbers or the
Rust span visitor need a fresh schema review. The printed line search
for the nearest comment neighbor may be quadratic on long runs of
comments. The joint parser, optional-type edits and normalization belong
to other groups. The standalone differential uses captured parser
replies, and the integration uses those groups' Rust originals.

## Verification and harness notes

[observed] The graph join (base, shared, lex, tree and format) verified
1,656 of 3,478 sites with 1,822 residual checks. The ABI join adds the
CST builder. Native and Wasm builds use the Lean gate. The 332 cases
passed on both native arms, Pilot and Wasm. The native overlay passed
the same 167 syntax and 1 validate tests as the stock control and both
additional probes. All 15 paths listed in evidence.json refused bypass.
The generator detects the public entry list in the overlay and inserts
conditional early returns. The extra controls cover the shared driver,
layout and token comparison. Each run requires the intended test to fail
by name. No compilation error counts as a successful refusal.

[observed] An early harness build reported E0659 on an ambiguous lexer
reference. The harvest now imports the needed crate items explicitly.
A scratch check that used the lex/tree prefix alone reported
`[LSR0102] unknown K function cs_fmt_tokens`. The actual check uses the
production join, and keeps the shorter prefix only for Wasm test assembly.
The Wasm test decoder hit the same Lean cutpoint limit as the node
formatter. Splitting its repeated loops into two sized reader helpers
fixed the build. See the lane friction report.

[observed] The first repository gate hit `spawnSync ... ETIMEDOUT` in
caps tests, issues and reference checks and reported `4 check(s) failed
in 60.25s`. The retry passed budget checks, 22/22 cap tests and issue
format, then reported `LLP references and metadata: spawnSync python3
ETIMEDOUT` and `2 check(s) failed in 60.04s`. Running python3 ref-check
independently returned `337 LLP docs, 2305 refs in 60908 files, 0 errors,
0 unchecked`.

[observed] The additional dependent contract-lower invokes fmt::format
directly from origin_set.rs and served_lowering.rs. Its unmodified
default suite passed 205 tests, with 3 full-width operand-limit tests
ignored by the suite. The adapter was reinstalled with the final native
library for this check. See oracle/lower.json for the invocation and
pins. No coverage is claimed for the dependent's implementation.

[observed] A third repository attempt again passed caps, all 22 budget
tests and issue format. The aggregate command exceeded its deadline
during the reference step with `2 check(s) failed in 60.01s`. The
standalone reference result above remains the verification for that
step. No changes were made to the repository budget or checker.

[observed] After the builds completed, the unchanged npm run check
reported `All checks passed in 22.25s`, including 22/22 caps tests and
2,305 references in 60,910 files. The clean check.sh run reproduced
evidence.json byte for byte. A branch diff whitespace check reports
`trailing whitespace` on oracle/vectors.tsv lines 97 and 101. These are
the two empty-file cases in empty_files_blank_groups_and_eof_are_stable.
Each line must have two tab delimiters for the empty source and result.
The rest of the diff passes the whitespace check.
