# Source lowering experiment

## Pointer slice

Workload and rule are fixed in the README. Each batch checks 250,000
pointers through Rust str or K byte slices. The K ABI validates UTF-8
again. Neither pointer loop allocates. The process peak includes both
implementations and the harness. Shared-machine noise and different
boundary work preclude a performance conclusion. Keep shipping Rust.

The slice uses explicit indices as in directory and layout_graph.
Lean leaves the lookahead bound checked dynamically. Mutation of the
escape alphabet exercises the otherwise valid path.

[Raw pairs](oracle/bench.txt) show K slower on this small workload,
with 1,536 KiB joint process peak RSS. The original build failed with
`error[E0463]: can't find crate for contract_lower` using only release/deps.
The harness now includes release/build/*/*/out from pinned Cargo.
The first evidence writer read a nonexistent laser-pin. It now reads
compiler-pin and hashes the executable.

## Root names

base 004 table uses byte comparison on collisions. The caller lends a
zeroable table and dense index list. The Rust adapter projects that list
back to the required HashMap type. 22 oracle cases include every split
of duplicate, empty and Unicode names. The group vendors Ct shared and URL
from contract/types and base 004 table unchanged. Foundation provides the
other base imports. Use one copy of each on assembly.

## Request text

The first 137 vectors include every inline fetch test input. The private
Rust helpers are compiled verbatim. Public calls link contract-lower.
The K template scan validates the entire line before emitting its first
secret. Statement projection retains lexical order and span identity.
A preliminary kmutate invocation could not run the bash source builtin
under sh (exit 127). The runner now invokes bash explicitly.

## Pages, signatures and schedules

The Rust driver links exact-plan and contract-types, uses the pinned
pages and timers modules unchanged and supplies literal expression
completions. A load_item instruction supplies a failing query key.
The K request dispatcher stops on the original scope or query-key
failure and retains the full cap. The timer vectors compare name lookup,
all schedule fields, gate selection, defaults, offending option and exact
error bytes, including infinity and NaN. The base 005 number renderer
supplies milliseconds. Sequence vectors compare all eight code requests
and the ended action. The signature stack visits ordered record fields
and handles a shape referring to itself. Borrowed payloads require a
live Ct generation until the builder copies them.

The first adapter build failed with `error: missing documentation for a
function` for header_secrets and send_using. After documenting those
functions the default contract-lower suite passed 205 tests. These tests
exercise source loading and the name map. They provide no timing claim
or guarantee that every surface and timer branch was reached.

## Tool reach

Forty additional cases link the pinned tools module with a real PlanBuilder.
They exercise skipped, pure, impure and unknown commands, recursion, direct
before indirect order, mutation continuations, conditions, child tools and
duplicate names. K uses three words per action for seen state and the
suspended caller. The syntax projection flattens nested bodies in source
order. First run of the fixture failed with E0451 on private surfaces.
Constructing ComponentTypes through Default then setting derives works.

## Request construction

Request rows borrow UTF-8 ranges and keep the first secret. Template
failure precedes a header newline. The ordered error stream can carry
both a fragment failure and an invalid origin. Local Plan projections
implement field pointers and form query decoding including malformed
UTF-8 replacement. Neither API was in the available Plan snapshot.
The first replay of the extended corpus failed test_cl_sources_230 on
all arms. The wrong unmatched-brace message was selected for a closing
brace. The Rust vector identified the differing bytes. The first page
fault campaign found a surviving invalid-stage/short-buffer guard, so
the K tests now exercise both conditions. No oracle answer was changed.

## Modules and declarations

The borrowed module index is sorted by UTF-8 bytes. The first matching
module stays distinct from the signature that won insertion. Direct uses
are frozen before declaration expansion. The admission vectors compile
the original selection block with a supplied set of view extensions.
The JSON vectors use the original effect marker on a real Plan. The
group copies base 005 pull and json unchanged. Owner and scheme lookup
uses the key tape and effect rewriting uses the canonical JSON writer.
This avoids retaining a parsed Rust value across the call. Insertion
moves a suffix of the output and conflict detection compares pairs.
Both have quadratic worst cases in the number of declarations. This
workload has no claim of matching BTreeMap performance.

The first sample of module faults accepted three changes. A seed
duplicate and an unused package with a matching scheme were missing.
The third change compared equality after already returning on equality.
See mutation-survivors.tsv. The new probe distinguishes all three in the
current code. The declaration probes also cover 127 as a control code
and the enum to string exception at the unification boundary.

## Resource arguments

The resource pass produces operation pairs, including a terminal
refusal after any preceding publication. This preserves the order of
fallible expression compilation. K uses one seen word per expression
and three words per live launch frame. Restarting with more frame
space clears seen. The cross-language projection represents bindings as
enclosing nodes and links derive and function references after indexing.
A helper call checks its depth before checking the arguments and walks
its body after them. The generator exercises GraphQL quoted and block
strings. The launch_set token scan is local because the Plan snapshot
does not publish it. The reference walk and keep_identity are compiled
directly from the pin. The projection is eager and serializes unused
derives and helper bodies too. It increases allocation and can exhaust
the Rust call stack on unusually deep syntax before K gets control.
No timing claim covers this adapter.

## Integrated observations

The Rust projection code is large relative to these small modules.
It crosses a slice ABI into K and translates the returned indices,
request tags and spans to the actual checked tree and builder. It is
test scaffolding. Most state in an integrated run still belongs to the
rest of contract-lower. A port of the whole job would share its checked
generation and builder instead of packing them for each call.

Native record imports suffice for scalar functions in isolation. Here
the foundation, Plan types, contract-types and base code exchange
records internally. The build uses PLAN's one-source order and the
lead's frozen declarations once. A duplicate PLAN_STATIC_PAGES in the
aggregate arose from two paths for the same Plan file. The two groups
now list the identical vendor path. On compiler 2f0700f0 the merged
source verified 7,914 of 13,844 sites. The remainder stay checked.
This check is independent of the standalone evidence.

An early Wasm build failed with
`error: wasm32 Lean certify gate failed (2058/4137 sites Lean-certified)`.
Separating success from error replay left
`wasm.cl_sources_packet (function 268) ... Lean cutpoint check failed`
and a similar failure for the header loop. Extracting the page and
header loops and the keep comparison and unrolling the two lengths
gave the same 81 outcomes on Wasm. See BLOCKERS.md for the reduced
shapes. The build still checks every generated vector.

The initial benchmark is preserved in [baseline.txt](oracle/baseline.txt).
The [repeat](oracle/bench.txt) checks 250,000 pointers per sample.
Median Rust and K times were 1,385,690 and 20,593,573 ns across nine
alternating pairs. All pairs accepted 150,000. K repeated UTF-8
validation at the ABI. The repeat used child rusage from a fresh Python
launcher and recorded 10,752 KiB peak, including inherited pages. The
initial 1,536 KiB was measured with time. These process totals cannot
isolate the two implementations' allocation costs. There is substantial
timing variation and no evidence for replacing shipping Rust.

## Generated inputs and mutation evidence

The native generator uses seed 0xc0ffee11620001. Each iteration
composes a pointer, request template, URL, GraphQL document and
substitute. The Rust private functions are copied verbatim at test
time. Header and request comparisons check the names, codes, ranges,
spans and error text. JSON comparisons cover owner and scheme
extraction and the effect edit against serde_json. The native run
uses 1,000,000 iterations. It also checks all 256 one-byte pointer
tails and native context lengths on both sides of 65,535.
Rust strings preclude malformed UTF-8. Invalid byte inputs exercise
the separate admission status at the K boundary. The generator is
bounded and biased toward delimiters. It leaves large JSON numbers,
the full language of URLs and arbitrary graphs as weak evidence.

The private stage and signature probes compare scratch capacity,
first failures and traversal order. Twelve individual changes in
oracle/seeds.tsv must fail a test on every normal run. The separate
kmutate campaign sampled three changes per file. Individual changes
and times are recorded, including the follow-up campaigns after
adding boundary probes. The launch campaign restarted after the
Plan vendor path moved during staging. Its earlier invocation printed
`FileNotFoundError` on vendor/plan/semantics/sources.lsrk and did
not produce a score. The final path is vendor/plan/sources.lsrk.
The supplemental adapter probes run after the original suites. The
trace check requires a post-call marker from every assigned module
across the three invocations. Suppressing any one marker fails that
check. Markers establish module reach, not every execution path.

## Supplemental limits

In the temporary integration copy I also ran
`cargo test --offline --locked -p contract-lower --test operand_limits -- --ignored`
with `RUST_TEST_THREADS=1` and the same library flags as the default
suite. All three full-width probes passed in 200.76 seconds. They
cover the 65,537-field collection, the large set and the ordinary
field read. These are supplementary to the default Cargo counts.

To reproduce supplementary tests after the main check, use the
integration copy with the generated library in its parent. Set
`work` to the physical path of `$CARGO_TARGET_DIR/sources-check`,
`RUSTFLAGS` to `-L dependency=$work --extern cl_ffi=$work/libcl_ffi.rlib`
and `RUSTDOCFLAGS` to that same string. Run Cargo in
`$work/integration`. The bridge only changes the copy. A fresh
check replaces it.

## Final replay

The standalone build on the pin in evidence.json passed 81 three-arm
tests and 81 Wasm exports. All 735 vectors matched. Lean approved
1,775 sites with 1,158 residual checks. The integrated targets passed
205, 177 and 3 tests respectively. The two unchanged default suites
reached six distinct module markers. The added target covered pages
and captured surface signatures as well. Rust continues to own the
other groups' bodies, including expression code, type services, Plan
building and origin services.

Both ignored origin model tests passed separately in 65.79 seconds
with `ORIGIN_MODEL_SEED=1162 RUST_TEST_THREADS=1 cargo test --offline --locked -p exact-engine-origin --test origin_model -- --ignored`.
The first replayed one session. The second exercised all 200 seeds
and validated the case floors. With these supplementary invocations
the two original suites passed 208 and 179 cases including their
normally ignored tests.
