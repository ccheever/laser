# Web modes audit response

The audit held both source files at rung 2. The current lane environment
selects Update 5. The full compiler and Rust identities are recorded by
the check in evidence.json. The fixes below apply to the audited group
only.

## F1. Axis products at and above 2^32

Commit 6d99d8d4e added the regressions before the fix. On the old K the
wasm replay returned status 2 instead of 0 for both web_modes_words
and web_modes_boundary. oracle/axis_edges.rs extracts the answers with
the original Rust words and boundary_ink bodies. The helper quotes only
the generated ASCII identifier alphabet. It collects the census map
as selector and rule pairs. The check regenerates the rows in scratch
and compares them with oracle/vectors.tsv.

The five plans have 31, 32, 33 and 70 binary axes and 21 ternary axes.
Each uses tuples 0, 5, 999999 and u32 MAX for words. Each boundary case
passes two tuples to reach selector generation. The 31-axis case lies
below the overflow boundary. The 70-axis case exceeds even a u64
product. All 25 cases check the exact answer and a one-byte-short
destination.

Commit 4f26bd747 refreshes vendor/plan/bridge.lsrk from kernel-helpers.
Both plan files are checked byte for byte against that owner. Each of
the six base copies matches snapshot 006. The check verifies the numeric
sources and the dependency selection in vendor/modes_join.lsrk as well.

Simply truncating the new overflow result would give the wrong digits.
K now decodes the low digit first using remainder and division, stores
the digits in a call-local arena and writes them in axis order. The
word and ink writers never multiply the radices. Where a table really
does need the entire product, K checks the high word before narrowing.
The Rust caller checks the same tag before allocating. A fixed tuple
uses just one slot. A folded pin accepts only tag 1 from kh_window_with.

test_web_modes_tuple_limits exercises the count and pin overflow tags,
the last in-range binary count, a fixed selection without enumeration,
and refusals in control, composition and window enumeration. These
synthetic inputs exceed Forma's limit of 64 published tuples. They
check the helpers directly.

## F2. An incidental call could satisfy the adapter guard

I reproduced S2 in scratch using the original Rust attribute and paint
bodies after web_modes_any on an empty slice. The former counter passed
and the saved answers matched stock. The new instrumented bindings log
the specific ABI export only after success. oracle/entries.rs names the
required export for each of the 34 probes, including shared operations
such as style_binding. A call made before a probe cannot satisfy it.

I reran S2 and the test failed at attribute with "missing expected K
export". Seeding paint alone failed at paint with the same reason. The
normal check runs both negative controls for every entry, returning the
observed answer directly or after a successful call to web_modes_any.
It verifies the incidental call actually ran. Both controls must fail
and the live answer must match the independent stock run. This guard
tests the designated call. The direct vector, mutation and generated
comparisons check the computation. Ordinary publication and package
runs omit the counters.

## Surviving boundaries and other observations

- The two setter mutations depended on Forma's identifier rule. Four
  new vectors exercise declared and undeclared empty names and values
  directly, including the trailing empty option in x|y|. The old
  equivalence explanations have been removed.
- The audit's M1–M10 and N1–N6 all failed its independent replay. The
  current mutation run joins each staged copy with all four vector
  files and private tests. The two literal-only JS substitutions run
  separately. The recorded sample is bounded and compile refusals
  count as refusals.
- K now selects whether to retain the initial bridge or printer error
  or name a later shape conflict. It merges the full u32 inset mask.
  The first link attempt exposed an incorrect boolean type. The
  corrected test includes disjoint high and low bits. An equal leaf
  now returns before checking a known token's unused slice count.
  test_web_modes_same_leaf failed on the old implementation.
- The adapter publishes only successful CSS prefixes. On a later
  invalid declaration, Rust may already have inserted earlier rules in
  a census that the caller discards. No post-error map equality is
  claimed. The Rust words wrapper assumes Forma identifiers contain no
  spaces. The ABI still uses u32 slice lengths. Inputs of 4 GiB or more
  were not exercised.
- The Linux audit's additional world_bundle failure occurred in a
  symlinked workspace. This run is on macOS. The harness preserves
  symlinks and records each host's actual package totals.

## Test coverage

The original two census tests still run unmodified on the stock and
linked builds. The viewport case already reached modes. The other
used sibling functions directly. An additional test-only module
includes that original file verbatim and supplies a local bridge import
for the shape test. K now supplies the loop bound through tuple
selection and the unset branch through the first style request. The
sibling bridge supplies the unset fact and renders the actual styles.
Both variants must pass the original assertions. Every request is
checked against Rust, the call multisets must agree, and 94 unique
rows in oracle/census.tsv are replayed independently on all targets.

All seven files remain byte-identical to the pin, with one coverage
row each. The four pin files remain at rung 0 because their failing
stock cases leave some inputs unobserved. No rung 3 is claimed.

## Final checks

On the current compiler, ./check.sh check rebuilt both release targets
and reharvested the stock data. All 892 tests passed on all three arms,
1,398 wasm calls passed, and ten million generated comparisons passed.
There were 34 matching entry answers, 34 skipped-call refusals and 34
incidental-call refusals. The shape test supplied five plan counts
and 2,197 read requests. Both captures matched. A clean git archive
with a new cache and RUST_TREE unset passed ./check.sh k after the
last private test additions.

The sample used seed 1212 and up to 40 faults in each of 13 files.
I added checks for frame tags 3 and 4, the shortest CSS declaration,
axis changes across a wrap, empty JSON followed by garbage, floating
and fragment mode tables, the largest representable tuple count and
the quotes in an outside press script. The per-file reruns of compose,
leaf and window_mode replaced their first samples. No production code
changed between these samples. I also seeded a<=0 and v<=0 in separate
copies of the window setter. Both failed at web_modes_setter.

The final tables record 443 of 452 mutations refused and nine
equivalences explained in mutation-survivors.tsv. One refusal needs
qualification. Removing the early exit at window_mode.lsrk line 118
caused the u32 MAX test to attempt billions of writes after exhausting
the buffer. The inner eight-second Node timeout stopped that mutant.
I verified the timeout separately. The outer kmutate runner classified
the nonzero exit as refused. The original returns -1 immediately.

The full command exited 1 after writing fresh evidence. Stock and linked
pin suites both failed the same 31 tests. The two normal census cases
passed in both runs. The 88 web targets passed 1,034, failed 50 and
ignored 250. The dependent passed 83, failed eight and ignored 21. All
failure names match the preceding macOS run. See oracle/failures for
output. The shared web join conflict is recorded in NOTES.md.
