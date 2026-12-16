# LLP 0043 — Keeping K simple at application scale

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Pilot, Sunfish, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0034, LLP 0037, LLP 0039, LLP 0040, LLP 0041, [Test roots](0043.026-test-roots.research.md), [Port survey](0043.027-everyday-port-code.research.md), [Reuse](0043.028-reusing-algorithms.research.md), [Proof order](0043.029-proof-order.research.md), [Records and edits](0043.030-record-families.research.md), [Check time](0043.031-check-costs.research.md), [Owner values](0043.032-owner-interfaces.research.md), [Portable owners](0043.033-portable-owners.research.md), [Host calls](0043.034-calling-the-host.research.md), [Data in choices](0043.035-data-in-choices.research.md), [Floating extrema](0043.036-floating-extrema.research.md), [Host inputs](0043.037-lending-inputs-to-the-host.research.md), [Repeating definitions](0043.038-reusing-data-definitions.research.md), [Joined definitions](0043.039-before-lowering.research.md), [Owner arguments](0043.040-owner-arguments.research.md), [Host modules](0043.041-host-modules.research.md), [Borrowed tables](0043.042-borrowed-tables.research.md), [Vx and K](0043.043-vx-and-k.research.md), [Comparative research](0043.044-cross-language.research.md)

## Question

[confirmed] On 2026-12-15 Charlie Cheever asked for research on a
side conversation about K's promise and the maturity of its compiler,
followed by independent brainstorming, reviewed sub-RFCs, experiments
and an assessment of each. The side conversation is a set of hypotheses.
It is not a ratified design or a measurement of author preference.

[inferred] Can ordinary K stay readable as an application grows,
without asking programmers to predict how the compiler creates
temporaries, chooses layouts or finds a proof? Test the smallest
change on a real port and its callers. Preserve explicit mutation,
lexical loans, bounded storage and visible failure. A change that moves
complexity into a fragile or slow compiler can still lose.

[inferred] Test [expert control](0000.000-fire-goals.principles.md#what-an-exact-request-means)
from the caller's side. Can someone read a call and tell which
argument may change, how long a loan lasts and how failure is
reported without reading the machine body? Can they change the record
layout or disable a target variant locally? If adding an optimized
function makes unrelated code spell out lifetimes, register names or
target tests, revise the design. If a target needs a new precondition,
make it explicit and check it before entering the routine.

[observed] The [earlier authoring study](0037-writing-k.research.md),
[verification study](0039-verifying-k.research.md) and
[pre-port repairs](0041-before-parallel-ports.research.md) cover
individual mechanisms. This study considers their interaction with
program size, reuse and independent checks of compiler semantics.
[The coordinator's snapshot](https://github.com/ccheever/laser/blob/57ddbe47cd85200857e4d45ff40807dd085f1951/llp/0042-parallel-exact3-port.research.md)
counts 309 Rust crates across three workspaces, with a dependency
depth of 14. The pinned reference is Exact3 fa6a2bcc0. These are
compiler trials. The coordinator owns the integrated port and its pin.

## Findings

[observed] From port/exact3 at 57ddbe47c, take the .lsrk files under
examples/exact3/layout and game/{math,render-core,audio,spatial,tiles,
mesh,input,scene}. Of 936 files, 446 have a vendor path component.
Excluding components vendor, oracle, repro, tests and test leaves
311 files and 45,999 physical lines. This is a selected sample.
It includes generated declarations and may include other test files.
Counts below are source spellings. The [feedback report](https://github.com/ccheever/laser/blob/57ddbe47cd85200857e4d45ff40807dd085f1951/examples/exact3/feedback/COMPILER-REQUESTS.md)
counts overlapping lanes against earlier pins. A reported issue may
already be partially fixed.

| Pressure | Evidence | Question for the trial |
| --- | --- | --- |
| Composition | 35 lanes in request 10. Only 14 sample files have a line starting with a quoted from import. Five check.sh scripts concatenate K files. | Can ordinary declarations replace stitching while keeping changes local and cross-target errors reproducible? |
| Reuse | Nine lanes in request 16. Of 2,508 slice mentions, u64, u32 and u8 account for 2,381. | Can one algorithm work over a closed set of concrete types with predictable build cost, symbols and failure behavior? |
| Nested data | Requests 18, 12 and 22. 616 record declarations, 198 FixedArray and 569 Arena mentions. | Can a field update or storage loan avoid wholesale copies without hiding the owner or leaving a stale alias? |
| Proof stability | 31 lanes in request 11. The [operand-order repair](0041-before-parallel-ports.research.md#operand-order) initially changed an existing 69/69 to 68/69. | Can equivalent checked spellings preserve both the first failure and the proof, even near the 32-variable limit? |
| Authoring | Requests 20, 23 and 31. 57 unit signatures. 156 bindings call a matching name, 30 in the audio mixer. | Can authors express effects and ordinary integer expressions directly, with precise diagnostics for unused results and edit intent? |

[observed] Unit counts use single-line signatures and calls with a
simple let binding by name. They do not resolve scopes. Search for
grouped signatures and generated copies before treating this as a
count of deletable lines. The high concentration of three scalar
types does not by itself establish demand for any one generic function.

## Independent answers

[observed] Pilot, native and Wasm share lowering. The [byte window
defect](0041.005-byte-windows-and-calls.rfc.md) and the deferred
length read show how these paths can agree on wrong code. A local
function declared to return unit also produced Boolean true when
its result was read in a K expression in the compiler under test.
Validating emitted checks with Lean does not validate that the
source was lowered to the intended operation. A changed source
or layout can additionally be hidden by stale build products.

[inferred] Treat compiler correctness as its own experiment and as
a condition on every other experiment. Write independent Rust
answers from source semantics or run the shipping Rust implementation.
Compare output bytes, modified state, first failure and ownership
refusals where defined. Require a deliberately incorrect change to
fail. Compare cold and warm builds with a changed dependency and
unchanged clients. Include edits to public type shape and private
behavior. Record exactly what the checker proves and where run-time
checks remain. Use a checked, unoptimized arm alongside optimized
code where available. Preserve a failing case even when all K
backends agree. No external dependency or additional CI service.

## Cost and confidence

[observed] The [record trial](0040.002.000-nested-row-slices.rfc.md)
reduced time on one layout batch while a single edit cost more.
The [byte loan experiment](0041.007-arena-byte-loans.rfc.md) approved
25/25 sites and verified the same grid-name answers across three
paths. The isolated K scan was fast. Building the arena byte by byte
made the combined path slower than the matched Rust iterator.
This does not establish parity on a shipping workload.

[inferred] Prefer a smaller source-level vocabulary, immediate
diagnostics and inspectable lowering. Measure source changes, proof
sites, compiler time, generated code size, peak memory and paired
runtime against equivalent Rust and shipping Rust when different.
Account for specialization fanout, allocation, boundary crossings
and LLVM settings. Use intervals and preserve gaps. A noisy tie or
faster isolated kernel cannot justify adoption. Keep the ports
experimental until ownership, correctness and every primary
integrated workload meet the production rule.

[inferred] Extend K only for evidence that generalizes to systems
work such as Ibex3's typed modules or Exposé's bounded buffers.
Do not assume dynamic dispatch, new allocation, inference of edit
permissions, or general proof search is necessary. A trial can be
kept as an experimental compiler improvement, revised with a specific
limit, or withdrawn. None of these dispositions ratifies a draft.

## Brainstorm

[observed] [Astra](reviews/0043-simple199.astra.md),
[Fable](reviews/0043-simple199.fable.md) and
[Neon](reviews/0043-simple199.neon.md) independently prioritized
answers external to the compiler. Each challenged specialization
inferred from type frequency. Astra proposed a declaration diamond
and testing first failure before changing data access. Fable asked
for normalized duplicates and a comparison with generation. Neon
proposed measuring bulk writes separately and checking warm builds
after private and public provider changes. All three asked us to
separate the speed of the scan from the cost of preparing its input.

[observed] A second search grouped single-line functions of at least
four lines mentioning typed storage in the sample. Ignoring comments,
whitespace, identifier spellings and the choice of scalar produced
one candidate pair with distinct names and element types,
[gm_array_f32 and gm_array_u8](https://github.com/ccheever/laser/blob/57ddbe47c/examples/exact3/game/math/array.lsrk).
Manual inspection found that even these call different functions,
gm_lerp and gm_channel. This approximate text search can miss differently
structured equivalents or mistake different operators for one.
It supports a bounded generation experiment and is poor evidence
for a general type system change.

[inferred] Run the following experiments. Compare the same inputs
before and after each. Preserve the original files on the port branch.
Replace the preliminary [call proposal](0041.008-call-statements-and-counts.rfc.md)
with the correctness and authoring trials below. Its three initial
reviews are inputs to the revisions.

- [0043.000 — Unit calls and independent answers](0043.000-unit-values-and-independent-answers.rfc.md)

- [0043.001 — Share floating-point record declarations](0043.001-shared-floating-records.rfc.md)

- [0043.002 — Keep proof variables for live checks](0043.002-proof-slot-priority.rfc.md)

- [0043.003 — Write a nested field of a local record](0043.003-nested-field-writes.rfc.md)

- [0043.004 — Test a finite family of slice algorithms](0043.004-finite-algorithm-reuse.rfc.md)

- [0043.005 — Use direct statements for effects](0043.005-everyday-k-statements.rfc.md)

- [0043.006 — Batch contiguous byte pushes](0043.006-contiguous-byte-appends.rfc.md)

## First design review

[observed] [Astra](reviews/0043-simple200.astra.md),
[Fable](reviews/0043-simple200.fable.md) and
[Neon](reviews/0043-simple200.neon.md) supported independent
tests before more syntax. The panel challenged the initial proof
priority rule, the value of a generator for one pair and the
fragility of a loop recognizer. The revision separates shifts
and mode diagnostics from calls. It drops the proposed emitter
pattern. Retain the two concrete loops as the production baseline.

[inferred] Apply one failure policy throughout. An ordinary refusal
can leave a specified result such as an appended prefix. A trap
terminates the job. Identify the first failing operation where
the interface supports it. Compare status on interfaces without
source sites. Never use bytes of discarded outputs to assert
equivalence. Match checked Rust arithmetic and explicit wrapping
operations. Record differences in toolchains, optimization, boundary
cost and available targets. Compare with shipping Rust separately.

- [0043.007 — Infer dynamic shift counts](0043.007-independent-shift-counts.rfc.md)

- [0043.008 — Explain edit intent for each parameter](0043.008-grouped-edit-diagnostics.rfc.md)

## Second design review

[observed] [Astra](reviews/0043-simple201.astra.md),
[Fable](reviews/0043-simple201.fable.md) and
[Neon](reviews/0043-simple201.neon.md) each considered all nine
proposals. They agreed on the first failure controls and lexical
shadowing. Fable requested the controls before the unit repair.
The second review also identified differences in NaN payload rules,
slot selection, the instant a nested store commits, append aliasing,
and the effect of nested shifts on literal widths.

[inferred] Use the smallest shared change for each. No fake result
in typed IR. Keep a single proof selection by resolved local identity
including annotation uses. A descriptor used to create another
descriptor counts as read. Use one typed path store. Compare quiet
NaN class and report payloads separately. Test a generator outside
the compiler only. Run warm provider flips for statements. Drop
bulk append if the real caller needs a different ownership rule.
Narrow shifts to the failing immediate pair, and use available
source names for diagnostics without changing public interfaces.

## Focused review

[observed] [Astra](reviews/0043-simple202.astra.md),
[Fable](reviews/0043-simple202.fable.md) and
[Neon](reviews/0043-simple202.neon.md) agreed to withdraw the
append operation. The direct caller has no capacity requirement.
Keep refusal semantics for all actual builders. The shift review
identified parentheses, named constants and checked contract
arithmetic as discriminators for any peer rule.

## Decisions after implementation

[inferred] The assessments in the nine linked trials give the
following dispositions. These are recommendations for the compiler
branch. They do not ratify a language specification.

| Trial | Disposition | Reason |
| --- | --- | --- |
| 000 | Keep | Reject reads of unit. Check independent Rust answers on all execution paths. |
| 001 | Keep | Nominal floating records remove an artificial module boundary. Measure the remaining call cost. |
| 002 | Keep | Skip unread immutable descriptors under proof pressure. Preserve runtime checks on unresolved sites. |
| 003 | Keep | Commit nested scalar field writes through a static path after computing the value. |
| 004 | Withdraw | The two real specializations are shorter to maintain directly. |
| 005 | Keep | Allow a named unit call as a statement. Continue requiring a decision on returned status. |
| 006 | Withdraw | No eligible caller needs the new operation. A validation-only caller can scan its bytes directly. |
| 007 | Revise and keep | Let a typed identifier guide its immediate arithmetic literal in a shift count. Preserve nested widths. |
| 008 | Keep | Explain the missing edit where it matters. Preserve parameter modes. |

[observed] The [updated requests](https://github.com/ccheever/laser/blob/dafe3507faf737b56c2ef912865e51b778c4316e/examples/exact3/feedback/COMPILER-REQUESTS.md)
rank Wasm storage, shared records, library imports and arena loans
highly against 2f0700f0. That baseline predates the Wasm storage,
byte loan and floating record trials. Record arrays remain a
frequent reason to author flattened data. The performance
[follow-up](0044-performance-control.research.md) separates source
claims, object observations and adoption evidence.

## Record storage in the next request list

[observed] On port/exact3 at dafe3507f request 18 groups five
distinct limitations and reports 14 affected lanes. The current
[record slice trial](0040.002.000-nested-row-slices.rfc.md)
addresses the loaned slice. In layout/shapes at 57ddbe47c,
exclusions.lsrk builds four points as eight i32 elements. The
sh_edge function in polygon.lsrk multiplies an index by two,
wraps the last pair to zero, and loads four coordinates. This is
a real caller for initialized local rows and read-only lending.
The input boundary of the full subsystem still uses packed words.

[inferred] Test a local FixedArray of ordinary numeric rows before
changing record fields, owner layouts or stack policy. Require
useful work beyond a declaration and a read of zero. Compare
the polygon edge operation and its four-point caller against the
current port and Rust with equal visibility. A representation that
requires packing at every API call can lose in the integrated case.
See the [local storage trial](0040.002.001-local-record-arrays.rfc.md).

## Reusing a standard library function

[observed] Request 10 on port/exact3 at dafe3507f still asks for
standard library reuse. A standalone probe on aebab20 passed the
contents of [fmt_bytes](../std/fmt_bytes.lsr) to
laser_ir::elaborate_k as the lowered body of std.fmt_bytes. It
returned seven functions with zero diagnostics. This did not test
a caller, proof replay, K source maps, caching or emission. Native K
discovery normally accepts only a simple sibling .lsrk filename.
Beam source files are a different language. Pointing the K loader
at an arbitrary Beam project could silently change how calls,
checks and diagnostics work.

[observed] In game/input/control.lsrk at 57ddbe47c, gi_case checks
equal lengths and compares pairs of bytes after gi_lower maps
ASCII uppercase to lowercase. Its caller gi_distance first checks
for a three-byte prefix. The existing library provides eq_slice_ci
for a bounded range and to_lower_ascii on single bytes. A useful
trial could replace the whole comparison or just the byte helper.
The boundaries differ by one call versus up to two per character.

[inferred] Compare reuse of a checked, bundled provider with local
K helpers or a second K implementation. Preserve one definition
if the compiler can use its actual body under ordinary K caller
rules. Reject an unsupported module explicitly. Avoid a broad
filesystem search, a new set of unknown builtins, shadowing a
standard name through a sibling or silently trusting certificates.
Measure an actual graph, including total time and memory on load,
warm edits, calls, proof costs, retained code and behavior after
a provider change. Use safe Rust eq_ignore_ascii_case, a matched
loop and the shipping caller if its contract agrees.

[observed] [Astra](reviews/0043-library209.astra.md) and
[Neon](reviews/0043-library209.neon.md) both caught the asymmetry
in eq_slice_ci. Only the first operand is folded. With two identical
uppercase operands this can give false. That rules out replacing
gi_case on its general inputs. Both preferred a named compiler
bundle with strict checking and no filesystem fallback. Fable's
plan limit left that seat open.

[inferred] Try [one byte operation](0043.009-bundled-byte-function.rfc.md)
first. Keep both calls and check the cost of losing inlining. An
import should give the author a real function with a normal interface.

## Decimal spellings

[observed] Request 35 on port/exact3 at dafe3507f affects color,
sdui-wire and svg-parse. At 1f70a6f, the lexer recognizes a
decimal exponent only after a fractional part. A local f64 written
as 1e-9 triggers LSR0105 and an unknown name e. The actual
apple/stamp/vendor/vector/svg/affine.lsrk at aa1a78cb3 spells its
f32 threshold 1.0e-12. K tokenizes each line and then the common
parser tokenizes the lowered source again.

[observed] A second difference affects answers. At 1f70a6f,
the test below returned false under Pilot and both native builds.
The [named coefficient trial](0041.001-floating-constants.rfc.md)
already identified this decimal. Parsing directly at f32 width
gives 0x3f800001, one step above the answer through f64. This
decimal exceeds the exact midpoint 1.000000059604644775390625.
The constant checker rejects it. Executable expressions still
round twice. Also a local f64 of 1.0e999 passes check but produces
an undeclared identifier inf in C. The common formatter writes
the debug spelling of the f64 value, which loses the input token.

```k
pub fn test_round() -> bool:
  let x: f32=1.0000000596046448
  return f32_to_bits(x)==1065353217
```

[inferred] Compare a shared decimal scanner with a K rewrite and
a diagnostic alone. Compare rounding directly at the selected
width with refusing discrepancies as for constants. Changing a
previously accepted answer needs a migration path. Keep zero
signs, prove the midpoint cases independently of the compiler,
and measure the effect on real modules and warm rebuilds. Preserve
ordinary integer tokens, ranges, identifier boundaries and radix
prefixes. A formatter must never convert a refused token into an
accepted number.

[observed] [Astra](reviews/0043-decimal218.astra.md) and
[Neon](reviews/0043-decimal218.neon.md) agreed that quietly
changing existing answers would hide a migration. Both asked for
exact arithmetic near midpoint cases and testing the formatter.
Fable's plan limit left the seat open.

[inferred] Try the [shared literal rule](0043.010-decimal-spellings.rfc.md).
Defer replacing the parser or changing the representation of
syntax trees until measured costs warrant either change.

## Names at the foreign boundary

[observed] Request 29 at dafe3507f affects four lanes. A record
field named default gets through check and fails in Clang. Similar
names appear in source and header declarations, field reads and
writes, imported prototypes and assertions on row layouts. The
ordinary C implementation already uses numeric local IDs.
Foreign declarations and generated Rust wrappers retain source
parameter names.

[observed] A distinct problem changes answers. With 4b006fb the
following function, built with --release --lean --emit-abi and
linked into an optimized Rust executable, gave Ok(8) for a slice
of four bytes and 33. Rust addition gives 37. The generated local
for the input length hides the second parameter. This does not
require a C keyword. Neither Pilot nor the ordinary three-arm test
calls this Rust wrapper. No parameters starting with _len_ or
named out_ret were found on function header lines in the 16 joined
samples or the three production joins from the decimal experiment.

```k
@export_abi
pub fn expected(data:Slice[u8], _len_data:u32) -> u32:
  return data.len+_len_data
```

[inferred] Separate declaration spelling from source identity and
layout. Preserve stable external symbols, readable ordinary foreign
names and offsets. Compare escaping reserved words and the escape
prefix with omitting names where possible or refusing the source.
Consider a source name that matches the generated return slot, a
slice length, an escaped field or the raw callee. Test from real
C and Rust consumers as well as within K. Keep the change local to
emission. Include cache reuse and the cost of compiling wrappers.

[observed] A second compiled Rust control at 4b006fb exported
an identity function with parameter out_ret. The safe wrapper
returned Ok(0) for 33 and Clang refused the generated C declaration
with duplicate parameter names. Changing the parameter to
laser_expected hid the raw function and produced Rust E0618.
These use the same scratch harness in report/keyword/old.

[observed] [Astra](reviews/0043-names221.astra.md) recommended
preserving every legal field name and checking both argument orders.
[Neon](reviews/0043-names221.neon.md) also identified the return slot
and raw callee, and noted Rust names that reject raw identifiers.
The Fable seat remains open under the provider limit.

[inferred] Try [foreign name selection](0043.011-foreign-names.rfc.md)
without changing the status convention, return initialization or
ownership checks. The previous module call study in LLP 0044.004
did not justify a general switch to link time optimization.

## Break in a match arm

[observed] At d310760, the following test passes in Pilot and
fails in both native test arms. The C emitter uses a switch for
a match and emits the same break statement for an exit from a
source loop and for the end of a case. In C both breaks exit
the switch. The Pilot propagates the loop exit through the match.
An integer switch has the same emitter pattern.

```k
sum Step:
  Stop
  Go

pub fn test_stop() -> bool:
  var count:u32=0
  for i in 0..<4:
    count+=1
    let x=Step.Stop
    match x:
      Step.Stop: break
      Step.Go: continue
    count+=10
  return count==1
```

[inferred] Preserve the source loop destination across intervening
switches. Generate one label after the loop only if a source
break needs to cross a C switch. Nested loops must restore their
parent's destination and switch context. Keep explicit cleanup
before the exit, normal case endings, continue, and the current
refusal of exits outside a loop. This correction applies to
existing programs independently of the payload trial.

[observed] The [loop regression](../crates/laser-cli/tests/outcomes/loops.rs)
now passes in Pilot, optimized and instrumented native builds
and Wasm. It includes a counted loop inside an outer match in
a while loop, two distinct exits to that while loop, and
continues in both loops. A separate Beam integer switch passed
all three test arms.

[inferred] Keep the control-flow repair independently of new syntax.

## Data in a sum variant

[observed] Request 14 on port/exact3 at dafe3507f covers seven
lanes. At d310760 its Definite(raw: i32) declaration fails on
line 3. The [earlier trial](0034.010.000-closed-outcomes.rfc.md)
deliberately deferred payloads. In layout/unit at f871cbfb9 the
Rust Available type has Definite(LayoutUnit), MinContent and
MaxContent. Its K counterpart stores a separate tag and i32.
The key builder ignores raw for the last two tags. A real test
constructs MaxContent with raw 9 and checks that equality and
hash agree with raw 0. A private K sum could make this invalid
pair unrepresentable, preserving the current scalar adapter that
tests inactive data at the external boundary.

[observed] The common IR has checked constructors, arm-local
bindings, exhaustive matches and payload layout. Beam allows
omitting trailing Copy bindings. The checker and Lean witness
traverse match arms without assigning new facts to their bindings.
A loop can revisit a binding with a different payload. This
needs testing before relying on deleted checks. Current Rust
outcome wrappers handle only fieldless sums. A parser change
alone would expose unsupported foreign representations.

[inferred] Compare keeping the existing pair, adding only private
single-integer cases and admitting general Beam payloads. Keep
the question of an external ABI separate. Require real private
construction and use, not just accepting the declaration. Check
the cost of layout, copies, verifying a caller and executing the
integrated key operation against the equivalent Rust enum and
the production boundary where it exists. Exercise two visits to
the same arm with opposite arithmetic safety, nested matches,
wrong or missing bindings, name collisions and rejected exports.

[observed] [Astra](reviews/0043-sums223.astra.md) and
[Neon](reviews/0043-sums223.neon.md) recommended trying a single
scalar and refreshing facts on each arm entry. The two reviews
differed on storage. Neither recommended exposing general
payloads through the foreign interface. Fable remains unavailable.

[inferred] Limit the [first trial](0043.012-private-scalar-cases.rfc.md)
to private values and an i32 field. Keep the adapter's fallback
to MaxContent, which is observable in the original K. Requiring
an error for an unknown external tag would change this client.

## Keeping fixed storage with its state

[observed] The remaining parts of request 18 at f871cbfb9 include
both an owner and a record holding sixteen bytes and a count.
At 9d7587d the owner fails at the field and the record at its
type. The [owner reader](../crates/laser-syntax/src/compact/owners.rs)
accepts unary types there. Ordinary parameters already accept a
length. Running the port's workaround verbatim, a separate count
record and an edit FixedArray parameter, passed its single push
in Pilot and both native builds. Replacing the second parameter
with an edit Slice passed too. Only the fixed parameter eliminated
all three checks. The slice still needs evidence about length.

[observed] The motion parser at that commit writes each declaration
to delta, a FixedArray of 48 f64 values, before merging the active
prefix. The grid lane update uses 64 i64 depths and 64 u8 occupancy
flags, both passed through views. A count and a buffer need not
move together on every access. Copying a whole buffer on each
update could dominate either workload. The grid research also
asks for a record with named inline arrays across modules.
The fourteen lanes cited by the request cover five issues together.
They do not all request this particular ownership model.

[observed] The [existing owner](../crates/laser-emit-c/src/owner.rs)
passes each field as a separate edit parameter. In a local instance
these are ordinary locals. Persistent instances live in host slots.
The constructor restricts both types and initialization. A separate
[paged trial](0034.005-layout-and-storage.rfc.md#temporary-arrays-in-paged-owners)
admits bounded temporary arrays but excludes persistent arrays.
Records instead have normal value copies, offsets, imported
layouts and public representations. The IR already computes
sizes and the C backend already has scalar array wrappers. That
alone does not establish projection, ownership or ABI semantics.

[inferred] Compare leaving state split, containing a fixed buffer
in a private owner, and storing it inline in a copyable record.
Require useful updates and reads, whole-value and loan rules,
correct behavior on a failed operation, bounds and initialization
on reuse, and a measured comparison with equivalent Rust. Measure
the real call, including any array copies. Evaluate a persistent
owner separately from the local and Wasm paths. A capacity bound
on one declaration cannot certify the whole stack. Keep the
question of larger test storage separate from the representation.

[observed] [Astra](reviews/0043-storage226.astra.md) and
[Neon](reviews/0043-storage226.neon.md) both chose the split
receiver for owners, in-place element stores for private
records and a separate decision before any new public layout.
Fable's plan limit still applies. A split argument list by
itself does not grant C aliasing assumptions. The ownership
checker and actual parameter conventions both matter. The
request's owner example has no refusal guard, so compare
both trapping and guarded calls. The investigation also found
an independent [array order defect](0041-before-parallel-ports.research.md#array-values-in-argument-order).

[inferred] Test [owner fields](0043.013-fixed-owner-storage.rfc.md)
and [private records](0043.014-fixed-record-fields.rfc.md)
separately. Retain the actual earlier array value before a
later argument edits it. Do not expose storage just to avoid
copying it. Inspect the generated loop and compare a loan,
an inline value and split storage at the same boundary.

### Review of inline storage

[observed] In the first round [Astra](reviews/0043-storage227.astra.md)
and [Neon](reviews/0043-storage227.neon.md) asked how to avoid
a temporary at slot creation and how to preserve value order
when an operand replaces a record. The revised trials specify
both. [Astra](reviews/0043-storage228.astra.md) and
[Neon](reviews/0043-storage228.neon.md) supported trying each.
Fable remained unavailable. No proposal has been ratified.

[inferred] Keep the two limits distinct. An expanded local
owner has separate locals with no single layout. Count array
data there and measure the actual padded host slot. A record
is itself a copyable value. Bound that full layout. For the
remaining length question, treat q.buf.len as a read while
checking loans even when its value can be folded. Revisit
field splitting only after checking the grid case.

## Revision plan after the December 15 lane reports

[observed] The [request list](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/feedback/COMPILER-REQUESTS.md)
still measures 2f0700f0. At 2cd2451f3 the Exact3 tree contains
19644 tracked .lsrk paths, including 13593 under vendor directories.
These count files, including tests and copies. They do not count
distinct programs, authors, or successful builds. The last merge
series starting at f871cbfb9 changed 121 research.md files.
This is a targeted second sample. Count an independent consumer
separately from the files that copy the same workaround.

[observed] Replayed the following on 07bfba9. The compiler work
remains on compiler/k-checked-windows. Use the port's
[examples](https://github.com/ccheever/laser/tree/2cd2451f3/examples/exact3/feedback/repro)
and the lane notes below. Local reproductions and logs are under
compiler-next/finish.EAPQkP/report/revision.

| Evidence | What actually works | Limit to address |
| --- | --- | --- |
| 09 and 10 | Both freestanding container builds succeed. The two-file float record checks. | This does not provide a persistent Wasm owner or arbitrary imported types. |
| 12 and [grid](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/layout/grid/research.md#owner-ergonomics) | The u8 arena example checks. Ordinary functions can take i64 slices. | Grid's Arena[i64] loan still fails. The signed host owner fails even after renaming signed-owner.lsrk to depth.lsrk to isolate the signature. |
| 18 | Record slices, local arrays of records and direct owner arrays check. | Fixed arrays in ordinary records still fail. The oversized array still exceeds the declared length limit. |
| [Rendering](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/game/render-core/BLOCKERS.md#frame-verifier-friction) | A direct nested numeric field assignment passes in all three test arms. | Pair(b:2,a:1) fails if a is declared first. Lean rejects no_trap on the widened sum and the six-word indexing loop below. |
| [Publication](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/engine/core-engine/fields/BLOCKERS.md#iterating-over-a-literal) | Passing the prefix as a parameter replays 4/7 sites. | Naming a byte literal inside the function revokes the whole proof mask. The diagnostic now names both loops. |

[observed] Minimal verification cases, using laser verify --lean.
The sum gets 0/1 sites. The loop gets 1/3. The index can only be
2 or 3. The sum is at most 8589934590. Do not certify either on
that observation alone.

```k
pub fn add(first,at:u32) -> u64:
  facets no_gc
  certify no_alloc, no_trap
  return as_u64(first)+as_u64(at)

pub fn read(grid:Slice[u32]) -> u32:
  facets no_gc, fuel
  certify no_alloc, no_trap
  requires grid.len==6
  var outv:u32=0
  for i in 0..<4:
    let axis=i%2
    outv=grid[2+axis]
  return outv
```

### Revised execution order

[inferred] First replay fixes against the actual compiler selected
by the coordinator. Report compiler commit, target, checked source
and retained checks. Keep the new
[layout multiplication case](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/feedback/layout-api/README.md)
on the compiler track. Clang 22.1.8 requests a missing runtime
helper on wrapping limb products even after the checked product
fix. A language construct for that optimizer choice would leak a
toolchain detail. Keep wrong answers ahead of convenience changes.

[inferred] Use the following as separate decisions. Each change
gets a bounded trial and independent review before it binds.

1. **Make ordinary bounds replay.** Separate literal-loop replay
   repair from new proofs about lossless unsigned widening and
   remainders with positive constant divisor. Recheck the functions
   above and the original consumers. A narrowing cast, a changed
   divisor, a shorter input or a wider source that may overflow must
   retain any needed check. Compare Lean time and residual checks.
   Withhold each deletion until its independent replay succeeds.
2. **Carry signed data through one call.** Test Slice[i64] in the
   nonpaged native owner interface before an arena loan. Require
   both extrema, empty slices, overlap rejection and no retained
   address. Seek another independent caller for an initialized shared
   Arena[i64] loan and assess that separately.
   Reject growth and writes during the loan. Measure copying,
   alignment, peak bytes and the real grid call. Do not generalize
   the byte representation to typed views by assumption.
3. **Finish storing data with its owner.** Execute
   [0043.014](0043.014-fixed-record-fields.rfc.md) for private
   records. Separate whole values and indexed operations from
   projected loans. Compare the same two-array grid transition with split
   locals, the existing owner trial and the Rust solver. Check
   prior copies and failed writes independently. Keep the cap until
   there is a measured case for larger inline storage.
4. **Test one source join.** Use the actual nested
   geometry from [engine/api](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/engine/api/research.md#authoring-friction)
   and [dash](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/canvas-painter/dash/research.md#compiler-and-harness-friction).
   First isolate the smallest remaining type that forces a join.
   Trial one nominal, numeric child across two modules. Require
   agreement on field order, padding, defining module and changed
   dependencies. Count files or duplicated declarations actually
   removed, cold and one-file rebuild time, proofs and call cost.
   Retain a negative test for two unrelated types of the same shape.
5. **Defer field reordering.** If another consumer needs it,
   trial named record creation in any order. Preserve source evaluation order, first trap and
   earlier by-value operands, then assemble in declaration order.
   Reject duplicate, missing, unknown and mixed positional fields.
   Test a later expression that edits an earlier argument. Leave
   call labels, generics and the public ABI unchanged.

[inferred] Start with one client per mechanism. Look for a second
independent client before expanding it. Drop a proposed surface
feature if existing spelling becomes clear after a compiler repair. Keep the
smallest useful subset if a wider version regresses compile time,
runtime, storage, ownership or verification. Continue independent
Rust comparisons at section and integrated boundaries. The measured
[grid deficit](0043.013-fixed-owner-storage.rfc.md#guard-placement-and-cost)
rules out switching production.

### Review and follow-up controls

[observed] [Astra](reviews/0043-revision229.astra.md) and
[Neon](reviews/0043-revision229.neon.md) both put correctness
and proof repair first, and both deferred changing field order.
Astra preferred the signed arena experiment first. Neon preferred
the existing signed host boundary. Fable was unavailable.
This is a proposed sequence of experiments.

[observed] On 07bfba9 the grid indexing reduction without its
precondition or certification read the fourth word at length four
and trapped at length three on all three arms. The sum of two
maximum u32 inputs was 8589934590. The flat float import and byte
loan passed three-arm tests. As a concrete module control,
[DashPiece](https://github.com/ccheever/laser/blob/2cd2451f3/examples/exact3/canvas-painter/dash/types.lsrk)
has one u32 and four gp_P points, each two f32 values. A scratch
test reading d.y passed in the joined version. The public point
alone checked. The public shape containing it failed on field a
before reaching the call. This example isolates nesting from bool,
array storage and arena parameters.

[observed] Replacing the grid loan with a length check after
push still returned false with the original one-byte arena
budget on all three arms. Changing just the budget to eight
bytes made the push and length test pass.

[inferred] Prefer the existing native slice convention first.
Use the eight-byte version to test a successful loan and the
one-byte original to test refusal. Keep the DashPiece experiment narrow and verify removed joins
before expanding it to engine records with booleans. Profile
resize separately from any language experiment. The 446 emitted
native checks and 1671 Lean sites count different things. Neither
number measures how often a check executes. Do not promise that
two new arithmetic rules can remove all those checks or permit
stronger alias assumptions.

## Everyday K trial decisions

[observed] The [research RFC and seven decisions](0043.015-everyday-k.rfc.md#decisions-after-implementation)
cover the December 15 lane reports. Independent panel reviews
led to separate controls for target linking, proof acceptance,
signed owner calls, nominal imports and private storage.
The simplified renderer reached 13/13 Lean approvals. The
unchanged 23-input set gained two approvals. Both candidate
Dash files still need a source join. The [integrated grid comparison](0043.014-fixed-record-fields.rfc.md#integrated-grid)
found the largest gap when solving with a one-step budget.

[inferred] Keep the six bounded changes, withdraw the proposed
one-level import and leave Rust in production. Profile the
resume path against cold execution before making further
representation decisions.

## Follow-up from the port audit

[observed] The [December 15 request list](https://github.com/ccheever/laser/blob/49a000de2/examples/exact3/feedback/COMPILER-REQUESTS.md#still-open-most-wanted-first)
reports 26 fixed, 11 open and 8 partially addressed from
45 original requests on compiler 9d7587d8. Another 35 brought
its total needing work to 54. These are snapshot counts.
The ranking estimates workaround prevalence, not severity.
Record composition leads at 123 directories. Multiple loops
in one function affect an estimated 86.

[observed] The [storage test](0041.006-wasm-container-storage.rfc.md#stack-observation)
now requests the symbol it reads. [Saved indices](0043.002-proof-slot-priority.rfc.md#saved-index-decision)
recovered three lost approvals in the actual module.
At 59b7037d2, replay of the five request 49 reductions gave
8/25 in key-cache and 4/7 in prefix-loops without rejecting
a function. The full queue still lost its loop proof with
2/34 approved. Nested search and scan each lost all three
sites. In scan the final accumulation may itself overflow.

[inferred] Keep these classes separate. A rejected loop
invalidates the function mask even when the failed edge
does not involve a particular access. Identify which edge
and candidate caused the rejection before changing arithmetic
rules. Keep the ordinary bounds checks on all unproved sites.

## Sharing complete data declarations

[observed] On compiler 91ed8193e and port 49a000de2,
[request 10](https://github.com/ccheever/laser/blob/49a000de2/examples/exact3/feedback/COMPILER-REQUESTS.md#still-open-most-wanted-first)
is first by reported workaround prevalence. The 123 directories
include several requests grouped together. This number cannot
predict the benefit of any single record change. The earlier
[one-level import](0043.015.005-nested-import.rfc.md#assessment)
would have removed no files from its first client's build.

[observed] The [Dash harness](https://github.com/ccheever/laser/blob/49a000de2/examples/exact3/canvas-painter/dash/oracle/check.py)
joins sixteen files before it appends the owner. Two are pure
type files. The painter file defines fifteen records including
a curve with four points and a fraction with a boolean. Dash
defines nine more, including a split with a piece containing
four painter points. These form an acyclic graph of ordinary
values. The joined owner builds with 455/599 sites approved by
Lean and 138 checks emitted. Even extracting just the already
supported numeric point fails at the standalone option check
in build_cmd.rs when selecting DashUnit.

[observed] The K importer reserves local slots before remapping
fields. ExportedRecord compares Ty values directly, so record
children would be compared by module-local number. The public
Sunfish hash includes directly exposed record arguments but
does not follow a public record's imported children. The host
owner command elaborates with no imports. Public records may
also enter foreign headers independently of any function.

[inferred] Can we share the two complete files without a new
language construct, altered representation or extra code at
runtime? Try explicit imports of plain copyable records across
the graph, including all named children with a single origin.
Keep ABI, row and ownership admission independent. A second
experiment would allow owner builds to consume type declarations
through the normal checked loader. Measure the cost of moving
the declarations with the same callers, oracle and compiler.
Check invalidation even when a leaf changes width or signedness
but the containing record's size does not change.

### Review and plan for Dash

[observed] [Astra](reviews/0043-graph246.astra.md),
[Fable](reviews/0043-graph246.fable.md) and
[Neon](reviews/0043-graph246.neon.md) each found the owner
build essential. Fable would keep booleans out of foreign
headers. Neon wants complete declarations there. Existing K
public functions also export an ABI (elaborate_fn), so a
K-only call convention would require a separate change.

[inferred] Try the [selected owner](0043.016-owner-imports.rfc.md)
first, [nominal graphs](0043.017-record-graphs.rfc.md) with their
cache keys next and [typed booleans](0043.018-boolean-fields.rfc.md)
with explicit validity conditions last. Keep these decisions
independently reversible. Require both files to leave the join
before claiming the combination helps Dash. Directory counts
do not predict the number of other beneficiaries. Measure compile
effects separately. A structural change alone gives no reason
to expect faster machine code. Reserve scalar replacement and
per-module proof reuse for separate measurements.

[observed] The first joint review by
[Astra](reviews/0043-graph247.astra.md),
[Fable](reviews/0043-graph247.fable.md) and
[Neon](reviews/0043-graph247.neon.md) challenged all three
admission rules. See the revised sections in each draft.

[observed] In the [Astra](reviews/0043-graph248.astra.md),
[Fable](reviews/0043-graph248.fable.md) and
[Neon](reviews/0043-graph248.neon.md) second round, the remaining
concerns included ambiguous pair identities, header collisions,
malformed slot graphs and target layout assumptions. The final
sections address them. No panel review ratifies a proposal.

### Dash replay

[observed] Compiler 502d4d285 on Apple Arm64, Exact3 K
[Dash at 49a000de2](https://github.com/ccheever/laser/tree/49a000de2/examples/exact3/canvas-painter/dash).
The port checkout and production Rust were left untouched.
Both control and trial used the same pinned sources, harness
and release flags. In a scratch copy reproduce the trial by
using the original oracle/check.py joined order, replacing
the following two complete entries with empty text and
writing the originals as siblings. Change every top-level
record in those files to pub record. Make no other edits to
the bodies.

| Original | Sibling | Number of declarations |
|---|---|---:|
| vendor/gpu/painter/types.lsrk | painter_types.lsrk | 15 |
| types.lsrk | dash_types.lsrk | 9 |

Prepend to dash_types.lsrk

```text
from "painter_types.lsrk" import gp_D, gp_T, gp_P
```

Prepend to the remaining code before adding the original unit or replay suffix

```text
from "dash_types.lsrk" import DashPhase, DashWalk, DashCubic, DashSplit, DashMeasured, DashChord, DashPiece, DashFrame, DashMeter
from "painter_types.lsrk" import gp_Verb, gp_Contour, gp_Curve, gp_D, gp_T, gp_P
```

[observed] Build unit.lsrk with --owner DashUnit --lean
--release --emit-abi abi --static-lib libunit.a --json. The
original Rust owner sequence passed on both. Replay the
decompressed oracle/vectors.bin.xz through oracle/replay.c
against the release replay library as in oracle/check.py.
Both passed all 1,520 frozen Rust frames. The 844 selected
frames plus 30 private cases passed in both versions on
Pilot, native -O3 and the instrumented native arm. This uses
the saved vectors. It does not regenerate the Rust corpus.

[observed] Both owner builds reported 455/599 Lean approvals,
138 emitted and 109 elided checks. Comparing verify --lean
--json after dropping elapsed times and source positions
preserved every site ID, reason and detail in the 144 residuals
and all 151 Tier 1 repair items. The residuals include 76
arithmetic, 57 bounds, four division and one slice obligation.
Six more are forward calls to dash_load_verbs, dash_extend,
dash_push_as, dash_measure_from, dash_cut_from and dash_outcome.
None declares a precondition. See witness_ctrl.rs for the
conservative call decision and emit_stmt.rs for actual
contract guards. These counters cover different sets.

[observed] Generated C from the first ROM declaration to the
end was identical after removing the host pairing fingerprint.
The two 43,184-byte archives had identical instruction sections
as reported by otool -t, excluding labels and addresses.
The complete C output differs in type declarations, assertions
and the pairing symbol. No claim about final executable bytes.

[observed] The actual request 10 flag, nested and type-only
files passed check. Modules, records and record-call each
passed their three-arm app test. The edit, contract and arena
variants still failed. Fourteen executable or mixed source
files still participate in the Dash join before the owner.

### Build and integration costs

[observed] Nine alternating pairs per comparison on a shared
Apple Arm64 host, joined first or Rust first in even rounds.
Intervals below are the 2.5 and 97.5 percentiles of 10,000
resamples of paired ratios with replacement, Python random
seed zero. Concurrent builds, host load and the small sample
limit interpretation. Peak RSS in KiB uses /usr/bin/time -l.
It is process memory, not retained geometry.

[observed] Nine release owner rebuilds with Lean per form at
12eca7f73 included process launch and archive creation. Median
wall time was 1,316 ms joined and 1,431 ms split. The median
split/joined ratio was 1.06 (0.81–1.44). Median peaks were
96,144 and 96,160 KiB. The owner path still builds one object.
Compiler 502d4d285 restores the separate script callback
check and agrees on all Dash results and instructions.

[observed] The port's oracle/bench.rs and adapter compared the
same Pattern::cut boundary with shipping Exact3 at fa6a2bcc,
rustc 1.100.1, offline release crates, optimized binding and
one codegen unit in the driver. Added -Clto=thin at driver
link to consume the release bitcode on this Mac. The default
link failed to parse the release objects. K used its checked
release static library. This includes K session and transport
work. No isolated equivalent-cost kernel or full renderer
was timed. The stock 128-cut trial at 12eca7f73 gave a median
K/Rust wall ratio of 1.58 (0.99–4.00). Identical geometry and
credit digests across arms do not test all rendering.

[observed] On the final compiler, increasing only the measured
batch to 2,048 cuts per process yielded a matching checksum
12487775542800252928. Median K/Rust wall ratio was 1.62
(0.74–3.18). Median absolute relative change between consecutive
Rust controls was 22%. Median process CPU ratio was 1.64
(1.50–1.64), with timing resolution of 0.01 seconds. Median
peak RSS was 3,280 KiB for Rust and 3,856 for K. CPU here is
user plus system time for the entire process. Wall time covers
the batch after four warmups. Even these longer measurements
cannot establish parity.

```text
# build ms and KiB
round joined_ms joined_KiB split_ms split_KiB
0 1280.17 96192 1745.67 96160
1 1144.03 96112 970.72 96192
2 1350.89 96144 1938.19 96128
3 1020.37 96160 1081.2 96128
4 1275.84 96144 1037.92 96192
5 1436.79 96112 1137.74 96144
6 1425.99 96160 1430.84 96160
7 1505.61 96176 1805.41 96176
8 1316.32 96128 4197.52 96160

# 2048 cuts, ms wall, KiB peak, s CPU, ms control
round Rust_ms Rust_KiB Rust_s K_ms K_KiB K_s Rust_A Rust_B
0 386.87 3264 0.11 491.9 3856 0.18 547.55 357.52
1 209.51 3248 0.11 545.68 3760 0.18 129.58 126.15
2 214.6 3280 0.1 681.44 3712 0.15 731.68 468.43
3 537.72 3344 0.11 491.88 3920 0.18 468.92 226.81
4 677.8 3360 0.11 452.81 3872 0.18 293.7 327.27
5 150.48 3184 0.11 693.04 3872 0.16 175.08 214.03
6 198.83 3376 0.1 432.88 3792 0.17 185.69 432.76
7 257.79 3248 0.12 189.71 3552 0.18 458.2 390.79
8 352.51 3312 0.11 571.07 3872 0.18 193.98 202.15
```

[inferred] Keep all three revised changes for composition.
Keep Rust in production. The benefit demonstrated here is
removing duplicated type input without losing checks. Profile
the boundary copy and allocator costs before proposing a
different representation. Separately measure the six forward
calls under a dependency-ordered proof schedule. No source
reordering should be necessary to get the same proof.

### Control for declaration order

[observed] A separate scratch control reversed four pairs
of functions (dash_stage and dash_load_verbs, dash_append
and dash_extend, dash_push and dash_push_as, dash_measure
and dash_measure_from) and exchanged dash_cut with
dash_outcome around dash_cut_from. Bodies and type imports
were unchanged. Owner approvals rose to 461/599. Comparing
the residuals by function, site kind, reason and detail
removed precisely the six forward calls. Emitted and elided
check counts were unchanged. The Rust owner sequence and
1,520 replay frames passed. The compiler still uses
declaration order. See also the earlier intrinsic_sum
experiment in [line breaking](0038-exact3-line-breaking.research.md).

[observed] On the same port snapshot, the request 01 variable
needle and four request 03 float cases passed all three test
arms. Request 02 unresolved calls and both request 07 duplicate
declarations were diagnosed. For request 06 all engines returned
8, 100, 1,024, 1,500 and 5,000 for the five byte budgets.
The original probe returns each count as the test status,
so the CLI reports five nonzero failures. A scratch copy
asserting equality with the requested count passed 5/5.

## Checked calls between real K files

[observed] At compiler 97e9c9cc0 the port's
[request 10](https://github.com/ccheever/laser/blob/74a884c05/examples/exact3/feedback/COMPILER-REQUESTS.md#cases-that-narrow-the-status-rows)
still has three signature controls rejected with LSR0203.
They combine a shared record with an editable slice, a
precondition with a record result, and an editable u32 arena
with a scalar result. Among the 123 directories counted by
the request list the number needing each form is unknown.

[observed] In [game/store](https://github.com/ccheever/laser/tree/74a884c05/examples/exact3/game/store),
query/dense.lsrk contains two public functions returning GsSpan
with length and arithmetic preconditions. The oracle's gs_run_hash
uses both. store/allocator.lsrk edits a six-field GsAllocator
under preconditions on three fields. Dash pattern.lsrk uses a
u32 arena alongside editable scalars. Its cursor stores
gp_Verb records containing three gp_P values. Removing declarations
from a join does not move any of these function bodies.

[observed] The K checker already requires explicit edit labels.
The C emitter checks requires at public entry and again at
many call sites. Imported contract expressions currently retain
provider-local IDs. Pilot retags shared values on entry and
return, but copies edited arguments back without translation.
The witness builder treats imported calls as opaque and forgets
the output and edited variables it tracks. Sunfish keys a record
by origin in public signatures, but treats an arena type as a
debug representation with the provider's record number.

[inferred] Extend the ordinary K call rule across files instead
of introducing a new calling convention. Can we support all
three reported controls and move the real providers, including
field-dependent preconditions and edited nested values, without
implicitly transferring ownership or accepting an unproved
contract at a call site? Measure against a joined build and
an independent Rust caller. Keep foreign constructors and
script imports separate.

### Recommendations for calls

[observed] [Astra](reviews/0043-sig250.astra.md),
[Fable](reviews/0043-sig250.fable.md) and
[Neon](reviews/0043-sig250.neon.md) independently emphasized
the type of each field, enforcement before mutation, edit
writeback, proof invalidation and reuse of compiled artifacts.
In laser-ir/src/elaborate.rs public functions set export_abi
even without the annotation. ImportedFnMeta copies facets and
certify. That resolves two questions about missing information.
It does not establish that an emitted check runs. The port's
Rust store-vectors binary reproduced oracle/base/vectors.csv
byte for byte, including 316 allocator and 245 query observations.

[inferred] Organize the trial by independently useful source
programs. Apply proof and cache tests to each affected surface.
Try [edits](0043.019-cross-file-edits.rfc.md),
[entry conditions](0043.020-imported-preconditions.rfc.md)
and [borrowed arenas](0043.021-borrowed-arenas.rfc.md).
Require all three request controls and real bodies. Do not make
a portability claim from the presence of one CLI test. Leave
unchecked entries, stronger alias promises, postcondition
summaries and new field reasoning for separate measured work.
A separate checked caller plus a checked provider can cost
more. Compare the same replay joined and split, and time a
matched Rust algorithm separately from shipping Rust observations.

[observed] [Astra](reviews/0043-sig251.astra.md),
[Fable](reviews/0043-sig251.fable.md) and
[Neon](reviews/0043-sig251.neon.md) requested revisions on all
three. The amendments separate record arenas, make formal
position explicit and require writeback tests against backing
storage. A proof of faster execution is still outstanding.

### Second review of calls

[observed] [Astra](reviews/0043-sig252.astra.md),
[Fable](reviews/0043-sig252.fable.md) and
[Neon](reviews/0043-sig252.neon.md) raised capture, trap and
runtime concerns. In laser-emit-c/src/emit_stmt.rs imported
ByVal arguments already go through one _ca_ temporary before
checks. In laser-ir/src/elaborate_stmt.rs mismatched labels get
LSR0109. In laser-pilot/src/lib.rs run_frame uses private copies
at public entry. Sunfish includes the compiler fingerprint in
addition to the public interface.

[inferred] Resolve these before admitting the forms. Refuse
an unlowered edit in both engines. Require the parent write
and the live element after failed growth. The new signatures
cannot propagate Fail. Shared dispatcher handling of that
outcome keeps existing calls working. Compare body traps by
status, never rely on rollback or inspect edits after a trap.
Native host callers must discard affected state. On precondition
refusal, check unchanged storage directly. Only literal u32
and bool values (including folded constants) enter the new
predicate fragment, keyed by value. dash_append stays private
in pattern.lsrk. A single K source graph builds the units
with the same runtime. Do not link external arena descriptors.
Assess nested elements separately only after all the stronger
checks in 0043.021. Retain the scalar trial if that fails.

### Executing across files

[observed] Compiler 898d84cde, port
[74a884c05](https://github.com/ccheever/laser/tree/74a884c05/examples/exact3),
Apple Arm64. The same store, Dash and request sources were present
at 5caf518f0. In scratch copies, all three 10-* signature
reproductions now check unchanged. The nested and boolean
declaration cases were covered by LLP 0043.017 and 0043.018.
The two examples in the README selection section pass together
on all three test arms. This covers the ordinary K signatures
in request 10. It does not measure how many joins can go away.

[observed] For the store use the pinned fa6a2bcc Rust tree,
the port's oracle/base/harvest.py prepare step, the five
environment paths set by oracle/run.py and the original
store-vectors binary. Compare stdout to oracle/base/vectors.csv.
Use generate from oracle/run.py to make the four tests below.
Use the following six K files to reproduce the split build.
Keep provider bodies and test logic unchanged.

- fields.lsrk contains GsSpan and GsAllocator from types.lsrk
  with pub added.
- dense.lsrk and staged.lsrk are query/dense and save/staged
  with imports of GsSpan. allocator.lsrk is store/allocator
  with an import of GsAllocator. Copy the GS_NONE constant
  where referenced.
- mask.lsrk is query/mask.
- app.lsrk imports both records in reverse order and all public
  functions of those providers. Append oracle/query/replay,
  the beginning of oracle/life/replay up to gs_replay_visible
  (exclusive) and the generated tests. The joined control uses
  the same text with declarations first and one GS_NONE.

| Rust observation | Count | Joined and split |
|---|---:|---|
| dense | 13 | pass |
| query | 48 | pass |
| permute | 184 | pass |
| alloc | 316 | pass |

[observed] laser test app.lsrk --json ran Pilot, native O3
and instrumented native. Release --lean wasm32 ran all four
exports under Node. In a negative control, change one bit at
byte 8 of dense, 40 of query and 28 of alloc. Replace the
first permute pair's second index by the first. All four
tests then fail on all three laser test arms. Flipping only
byte 28 in the first permute row has no effect because
gs_replay_permute reads the index at byte 24 as u32.

[observed] Release --lean native build reports 107 elided and
85 emitted checks for each graph. Joined reports 139/239
Lean sites, split 119/204 across all six modules. The 35
moved calls account for the difference. The joined residual
list includes 15 call_requires. In laser-verify/src/witness_stmt.rs
a local Call has a proof site. An imported BuiltinCall visits
operands and forgets outputs and edits. lean_mask.rs keeps
its preconditions checked. Inspecting emitted app.c confirms
checked arithmetic and preconditions before gs_dense_piece.
The split verify command alone reports the root, 94/152.
Do not compare that number to the whole graph.

[observed] Start the Dash trial from the two type files and
the remaining replay and subset in [Dash replay](#dash-replay).
Move accept.lsrk and pattern.lsrk together, leaving local
copies of the constants. Expose dash_single, dash_active,
dash_extend and dash_accept. Move cp_point, dash_verb,
dash_load_verbs, dash_extent and dash_authored to staging.lsrk,
which imports gp_P and gp_Verb. Expose the last three functions.
Import only referenced names. Use the same frozen replay,
release options and C caller. The five-file graph passed
1,520/1,520 frames, then 844 u32 status and 30 bool tests on
all three arms. The release Lean Wasm subset was 1,069,816
bytes and ran the same 874 tests in Node. None of the five
borrowed helpers was a Wasm export. This moves executable
bodies for ordinary K builds. The selected native owner build
still requires type-only dependencies.

[observed] Also import only dash_extend. Feed 2.0 then -1.0
to a four-byte arena, limit two, sound true and total holding
the bits of 4.0. Expect false, one retained 2.0, sound false
and the original total. All three test arms and 32 calls on
one Wasm instance passed. Unused dash_accept remained hidden.

### Comparing the dense query loop

[observed] This measures gs_run_hash, not a shipping store.
Use only the two dense functions, GsSpan and a public copy
of gs_run_hash. Compare one file and a separate dense provider.
Use --release --lean. The measured static archives compare
byte for byte with the final compiler's builds. The Rust
comparison is a local translation of the same algorithm
with assertions matching requires, checked arithmetic,
explicit wrapping hash operations and a status plus output
entry. Use rustc 1.100.1, opt-level 3, overflow-checks yes,
panic abort, lto no, one codegen unit. Use a separate rlib
for the split dense helpers. Rust internal calls return
pairs directly and the optimization boundaries may differ.
Both variants use borrowed u64 slices with no heap work in
the loop. The independent reference scans one bit at a time.

[observed] For i from zero to 511 generate eight mask words
and eight source words. Start state 17. Each draw updates
state modulo 2^64 by multiplying by 6364136223846793005
and adding one. For i modulo four use one draw, all ones,
the intersection of three draws, or zero respectively.
Draw one source word after each mask word. Pass the first
(i/4) modulo nine words using integer division. Split unless
i is divisible by seven, primary unless divisible by three.
Check each answer against the reference on every iteration.
The Rust port oracle above independently tests shipping
behavior, without a shipping timing comparison here.

[observed] Eleven alternating Rust/K/Rust and K/Rust/K
triples for each boundary. Each process checks 128 passes
through the 512 inputs. CPU is process user plus system time
from wait4. Wall time covers only the measured loop. Divide
K by Rust using the average of the two outer observations
for the repeated implementation. Report median and full
observed range. Last column is median absolute difference
between outer CPU times divided by their mean.

| Boundary | CPU K/Rust | Wall K/Rust | CPU variation |
|---|---|---|---:|
| Joined | 1.474 (1.392–1.575) | 1.942 (1.188–3.457) | 2.6% |
| Split | 1.468 (1.433–1.580) | 1.498 (1.063–3.790) | 1.2% |

[observed] Median process peak RSS was 2,656 KiB for each
arm. Wall variation was 26% joined and 46% split. A shorter
in-process trial also varied widely. No Wasm timings.

[inferred] Keep Rust in production. Both CPU ranges favor the
comparison implementation. We cannot attribute the gap to
the module boundary from these numbers. Test eliminating
redundant checks under verified facts and measure the cost
of the status ABI before considering more language features.

### Independent review of the changes

[observed] [Astra](reviews/0043-sigcode254.astra.md) and
[Neon](reviews/0043-sigcode254.neon.md) challenged warm reuse
and argument capture. The revised regression checks a caller
rebuild, executes a newly valid input, and puts an observable
nontrapping edit after an earlier trapping argument. Direct
native and Wasm entry checks observe unchanged state on
precondition failure. [Astra](reviews/0043-sigcode256.astra.md)
and [Neon](reviews/0043-sigcode256.neon.md) also reviewed the
Wasm amendment. The arena-origin test now requires a caller
miss by name and executes the relinked native library. Eighteen
focused CLI tests passed across signatures, shared records,
record calls and Wasm storage.

## Evidence for loops that share a function

[observed] Replayed the five [request 49 reductions](https://github.com/ccheever/laser/tree/0b618a2e6e/examples/exact3/feedback/repro)
with compiler 2fc6d632e and its Lean 4.36 checker. Saved the
actual .lsrw argument to each verify --lean invocation.
A temporary Lean program imported LaserCheck and called
checkFnMask in order, then checkOneStmt on failing bodies
using the same hypothesis lists, enclosing loop cuts and tags
as Checker.lean. No modified checker supplied a verdict.

| Case | Lean approvals | First failing check |
|---|---:|---|
| prefix-loops | 4/7 | none |
| key-cache | 8/25 | none |
| scan | 0/3 | second loop, end variable 3 lacks both direct range bounds |
| nested-search | 0/3 | inner loop, end variable 5 has no remaining facts |
| full-queue | 2/34 | test function, first call inside the loop, post-call cut 2 |

[observed] The scan's first loop has range facts for end at
its head. After two possible breaks only a relation between
end and the slice length mentions end. In nested-search
the outer head has no facts after filtering multiple continues.
The inner endpoint props was initialized by unsigned division.
The Lean rule exprValueFitsTy needs two direct bounds for
a variable. Witness generation currently offers the same
indexed certificate to every break of one loop, likewise to
every continue. Different incoming fact orders can defeat
that certificate even when each path has the fact.

[observed] In full-queue the many later view lengths fill
all 32 tracked slots. Lean includes the guard for fresh
loop variable 33. The first call's four postconditions in
the witness omit that guard. In witness_ctrl.rs the guard
candidate uses a lookup in the ordinary scalar map. The
checker sees five hypotheses instead of four. The counted
loop's entry, back, normal exit, endpoint and write checks
all passed. The actual [state port](https://github.com/ccheever/laser/blob/0b618a2e6e/examples/exact3/engine/core-engine/state/BLOCKERS.md)
expanded its first seven cases to avoid this failure.

[inferred] Fix producer and checker agreement before trying
a stronger abstract domain. Can we restore ordinary loops
using the existing proof language and the exact checked
edges? Consider preserving stable fact order, individually
proved branch joins or changing edge identities. Compare
producer time, certificate size, checker costs, proof strength
and independence. Do not let an untracked operand become an
assumed value. Require invalidation on mutations and keep
checks for possible overflow, invalid tails and bounds errors.

### Which loops should we repair first?

[observed] [Astra](reviews/0043-loops257.astra.md),
[Fable](reviews/0043-loops257.fable.md) and
[Neon](reviews/0043-loops257.neon.md) independently
recommended aligning the serialized induction variable and
proving each jump against the facts at its source. Astra
also asked to audit retries and distinguish breaks from
normal exits. Fable called out division endpoints. Neon
suggested lifetime-based slot reuse as an alternative.

[observed] I reproduced both authoring costs in scratch
copies from the same port revision. The state vectors
with the first seven cases put in a loop failed at function
72, with 772/890 sites approved. Inlining the paint property
search into the reader left 2134/2861 sites approved and
functions 79, 128 and 132 failed. The first failed check in
79 was a variable upper endpoint with no direct bounds.
Unmodified state and paint passed at 844/907 and 2274/2863.
The rewrites change the denominator. Compare behavior against
the Rust vectors and measure proof changes on identical inputs.

[inferred] Keep the ordinary language. Try
[guard agreement](0043.022-counted-guards.rfc.md),
[edge proofs](0043.023-loop-edge-proofs.rfc.md) and
[endpoint ranges](0043.024-loop-endpoints.rfc.md).
Sorting cannot restore a missing fact or reconcile distinct
derivations. Slot reassignment changes identity throughout
a function. Defer both. Check the restored loops, mutations
and unchanged packages before drawing conclusions about
coverage or speed. No production decision follows from
better static coverage alone.

[observed] [Astra](reviews/0043-loops258.astra.md),
[Fable](reviews/0043-loops258.fable.md) and
[Neon](reviews/0043-loops258.neon.md) challenged the
proposed use of statement positions as edge identities.
Their alternatives include stable incoming fact order,
a checked choice among proof lists and jump ordinals.

[inferred] Try the producer alone first. Stage the trials
to separate order from missing endpoint facts. Require
exact list order for the guard, an old-checker control,
and observable results in addition to coverage. Inspect
the generated loop before claiming fewer dynamic checks.

[observed] In the second round [Astra](reviews/0043-loops259.astra.md),
[Fable](reviews/0043-loops259.fable.md) and
[Neon](reviews/0043-loops259.neon.md) agreed to stage
the experiments. A later join cannot change earlier jumps.
Fable flagged holes in a prefix when a fact disappears.

[inferred] Keep the checker fixed. Try only earlier joins,
keep the exact positions of surviving facts where possible,
and use an ordinary certificate verified in all contexts.
A dropped position cannot excuse a failed proof. Stop
when the five reductions and both rewrites pass the old
checker, negative controls fail, unchanged inputs lose no
sites and witness size and time are acceptable. Do not
extend the wire format for a hypothetical future need.

[observed] After the broad trials, [Astra](reviews/0043-loops260.astra.md),
[Fable](reviews/0043-loops260.fable.md) and
[Neon](reviews/0043-loops260.neon.md) supported testing
a single isolated retry. Fable asked for byte comparisons,
explicit precedence and per-function approval sets.
Neon pointed out that unrelated mismatches remain open.
Astra requested guard lifetimes and full rollback checks.

## Compiler identity during the port

[observed] [Request 50](https://github.com/ccheever/laser/blob/0b618a2e6e/examples/exact3/feedback/COMPILER-REQUESTS.md#50-identify-the-compiler-used-for-an-audit)
fails with an unknown command on 9e7fb24d2. In
crates/laser-cli/src/build_cmd.rs, git_rev_short runs Git
from the caller's working directory. With separate port
and compiler checkouts, generated files can credit an
unrelated revision. LLP 0015.002 already supplies a
compile-time compiler source fingerprint.

[observed] eb374b3ab prints package version, build HEAD and
the tracked source fingerprint on one line. In response to
[Astra](reviews/0043-loopcode263.astra.md) and [Neon](reviews/0043-loopcode263.neon.md)
the fingerprint includes the CLI build script. Incremental
checks passed for archives (unknown), loose and packed refs,
linked and detached checkouts and reftable. In a different
repository C and Rust banners both credited eb374b3ab709.
Record binary, toolchain and external Lean versions separately.

## Loop results

[observed] Compared 2fc6d632e to 9e7fb24d2 with the
original Lean executable throughout. The guard alone
recovered full-queue and bounded state. General reordering
passed all five small cases but failed the restored reader.
A prefix applied to every endpoint also broke previously
passing paint code. Only the selective retry met both gates.
The following measurements use the same K input in each
pair. A passing cutpoint check still leaves unproved
operations checked at runtime.

| Input | Before | After | Extra witness bytes |
|---|---:|---:|---:|
| Queue | 2/34 | 33/34 | 32 |
| Key cache | 8/25 | 8/25 | 0 |
| Nested search | 0/3 | 1/3 | 1192 |
| Prefix | 4/7 | 4/7 | 0 |
| Scan | 0/3 | 2/3 | 289 |
| State as ported | 844/907 | 844/907 | 0 |
| State with seven steps rolled up | 772/890 | 828/890 | 35 |
| Paint as ported | 2274/2863 | 2274/2863 | 33 |
| Paint with lookup inlined | 2134/2861 | 2270/2861 | 4799 |

[observed] All nine passed. Comparing function masks found
226 newly approved sites and no loss. The unmodified paint
test at index 134 also needed the fresh guard, with no mask
change. All 23 other assemblies from the previous calls
trial kept identical witnesses, 17,759,022 bytes, the same
verdicts and 14,542/20,327 approvals. This preserves the
previously documented failures too. These are overlapping
programs and comparisons, not counts of unique operations.

[observed] The restored state test keeps 39 bounds checks,
17 overflow checks and six slice takes across its package.
Scan still checks addition. The small paint search retains
multiplication and tail checks. Generated C for scan reads
the byte after the loop guard, increments directly and
calls laser_u32_add_checked on accumulation. The unused
product in the small paint example is poor speed evidence.

[observed] Used the state and paint suites from the above
port revision, including their archived Rust vectors
(67 selected state cases and 670 paint rows). On original
and restored sources, 81 state and 76 paint tests passed
per version in native optimized, native instrumented,
Pilot and separate release Wasm calls. I did not replace
the shipping engine. For the two small reductions, a
separate Rust driver checked 13,654 scan inputs and 4,320
paint inputs against the release ABI. This includes empty
ranges, offsets past the end, skipped and invalid tails,
and scan lengths 65535, 65536 and 65537. Rust used
checked_add and overflow checks. The large additions
trapped where the reference reported overflow.

### Verification cost

[observed] Seven alternating before/after pairs per group
on the shared host. CPU is the summed verifier process tree
time from wait4. Lean replay is a separate run on the saved
witnesses. Peak memory is the largest process RSS in the
group. The table gives medians in ms and KiB. Ratios are
paired new/old CPU medians and observed ranges.

| Group | Verify CPU | CPU ratio | Lean CPU | Peak RSS |
|---|---:|---:|---:|---:|
| Five reductions | 118.8 → 118.2 | 0.996 (0.935–1.039) | 29.5 → 29.9 | 7824 → 7744 |
| Restored ports | 2304.1 → 2326.8 | 1.012 (0.954–1.026) | 139.0 → 140.8 | 82288 → 82416 |
| Original ports | 2235.8 → 2250.9 | 1.018 (0.968–1.038) | 145.9 → 145.2 | 82384 → 82384 |

[observed] For the same groups, median CLI elapsed time
less its reported Lean phase was 179 → 124, 3094 → 3582
and 2643 → 2674 ms. These include front-end work.
Restored end-to-end wall ratios ranged from 0.66 to 1.78.
The extra pass has a cost. There is insufficient evidence
for a compilation speed claim.

[observed] Runtime measured separately on 12,000 calls per
process, 4096 bytes, first low byte at 2825, positions
cycling through 0 to 66. Eleven alternating Rust/K/Rust
and K/Rust/K triples, same checksum, release Lean build and
optimized Rust with overflow checks on. Median K/Rust
CPU was 0.938 (0.858–1.072), wall 0.934 (0.597–1.348)
and RSS 2464 KiB for both. This isolates a synthetic scan.
No shipping Rust timing or integrated parity follows.

### Review of replay

[observed] [Astra](reviews/0043-loopcode261.astra.md) and
[Neon](reviews/0043-loopcode261.neon.md) prompted the lazy
rebuild, length forms and a guard against new function
notes. In the [second review](reviews/0043-loopcode262.astra.md)
Astra asked to keep the write set constant while changing
just the second jump. Added that control. The three
previous tests in outcomes/replay.rs were missing from
the integration test root. All six now run.

[observed] [Neon](reviews/0043-loopcode262.neon.md)
questioned the temporary diagnostic table. In witness.rs
the shared fields written before selection are contract
index ranges, identical for both attempts, and projection
counters. A counted loop excludes projection. Only the
selected builder contributes site records, function notes
and result hints. Checker.lean checkFnMask clears all
approvals and ensures on a failed cut. There is no
approved first-pass set to lose in the targeted function.

[inferred] Keep these producer changes and the old checker.
The octagon's false-guard proposal is still limited to
candidate generation. Exit facts must pass normal and
break proofs independently. Separate evolving the abstract
domain from this repair. Start expressions and arithmetic
endpoints have different rules from variable endpoints.
One retry can still fail. Do not assume a stronger fact
or change runtime behavior to make verification pass.

## Next evidence

[observed] [Passing behavior](0043.025-passing-behavior.research.md)
compares actual Rust targets, 17 rejected K declarations
and two experiments with ordinary K functions.
