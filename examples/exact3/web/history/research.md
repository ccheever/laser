# Static history port findings

## What changed in the second pass

Variable byte comparisons in bytes, route_instances and web_keep now
check offset and remaining length before a byte loop. A suffix that differs
only at its last byte, a short suffix, an empty match at the end and an
offset past the end have distinct tests. The earlier compiler accepted
some of these even on a mismatch. The compiler used for this run checks
unresolved calls and duplicate definitions. The history sources use no
float literals in f32 arithmetic or Slice[i64]. The wasm32 build fits
the default stack. The sibling routing helper retains its own bounded
eq_at comparisons and is exercised by the generated session differential.

Shared types come from the lead's types.lsrk. Internal joins and source
records are private to history. The helper and consumer functions share
one translation unit, since a function taking an arena or internal
record cannot cross this ABI. The public boundary uses u32 words,
byte spans and indices. Base snapshot 006 provides JSON quoting, decimal
parsing and rendering, Unicode, SHA-256, radix and ASCII operations.
The sanitizer owns fragment wrapping. The routing group owns the template
selector in vendor/web/routing_bytes.lsrk. The plan owner still decodes
the bytecode. The current routespec pattern splitter does not produce
the plan, action access sets or mounted view.

## Data flow

* Fragment tracing builds a union graph. At each branch K merges saved
  stack and local origins. It traces only the returned value or requested
  destination. The branch condition contributes no characters. The
  action table now includes the sibling's transitive StoreSlot accesses.
  The plan-wide Rust write cache is unnecessary for correctness. The
  isolated adapter repacks accesses on every query.
* The instance schedule is a stream of tagged operations. A host owns
  the in-progress census and supplies the output of a view, expression,
  hook, template or binding operation. K picks the sequence, including
  reverse slot edits and the cold stop. The token scan uses Rust-compatible
  Unicode identifier boundaries and skips quoted strings with escapes.
  The reference harness records decisions and separately compares strings.
  The end-to-end test remains the check for interaction across requests.
* Kept slots use explicit component paths and arm indices. Guards restrict
  the sorted set of possible routes. The type walker caches raw SHA-256
  values by index before applying the 64-level limit, just as Rust does.
  Child digests are serialized as decimal JSON arrays. A second ordered
  tuple pass removes ambiguous declarations and preserves disjoint ones.
  K builds the scope document and emits the leading sixteen hex digits.
  The order of template choices matters when one branch contains another.
* Split activation consumes the complete plan binding table. The cold
  path returns tab indices into a live snapshot. Witness requests pass
  completed observations back to K in document order. That lets K stop
  before a later boot that could fail. Width parsing compares the bits of
  finite positive values and treats NaN, infinities and signed zeros as
  absent, matching the Rust filter. Visit id parsing also covers the
  largest u64, a leading plus, overflow and invalid text.
* The scroll code follows arm parents, resolves lexical frame indices and
  distinguishes a tab region used by a stack from an unrelated repetition.
  The tab helper requests constant evaluation only for unselected When
  regions with an accessibility role binding. It consumes finite labels
  and event names from the sibling projection and admission APIs.
* The settings decoder receives a tagged Value tree. It walks fields in
  the input order and defers missing-field errors until a struct ends.
  Positional struct inputs, nonzero u32 values, missing namespace fallback,
  rejection of unknown fields and nested Legacy paths are explicit K
  decisions. A fixed validation stack is bounded by the schema. Invalid
  deeper values stop at their first wrong tag. The host transfers the
  input tree iteratively. No serde derive or from_value runs in the
  adapter. Rust's escaped diagnostic spelling uses a committed range table
  regenerated over all Unicode scalars during the check.

## Audit follow-up

A test that only samples bare panes cannot detect an unconditional
claim to modal presentation. The new probes start from the compiled
declared-split fixture. They change the presence of the key, back and
presentation bindings independently. Rust evaluates its own pane,
placeholder, modal, modal ownership, two property ownership decisions
and width. K receives the projected input and must reproduce all
fourteen bytes. The initially hand-written site model is gone. The same
fixture supplies all four combinations of persistence and owner state.
Only an unowned persisted slot can satisfy a valid settings reference.

Rust skips quoted spans before trying a token replacement. An empty
source never enters the loop. An empty needle at an unquoted byte makes
no progress in Rust, even after a quoted prefix. K returns -3 there.
The fixture for this refusal runs separately from the harvested Rust
answers. The empty and wholly quoted cases run through both languages.

The generated bindings contain unsafe calls. The private Rust probe
keeps the crate's forbid(unsafe_code) and links a separate rlib via
Cargo's final rustc invocation. The driver reads the actual test program
and dependency paths from Cargo's JSON output. It runs the two private
tests from the web package directory. This also works with the pin's
per-crate output directories.

## Evidence and limitations

The control builds the original pin. A separate scratch tree adds private
probes and reads the original fixtures. The linked tree replaces bodies
and leaves all Rust tests in place. The three Cargo targets are separate
because a restored archive timestamp previously caused a stale probe
binary to be reused. The application digest tests need a git index of
the supplied apps. A scratch index supplies those paths without changing
the archive. No pinned fixture, expected diagnostic or ratchet is updated.

The native differential generates one million cases per entry. The
script grammar combines anchors, quote delimiters, escapes, line breaks,
control bytes, non-ASCII identifiers and adjacent tokens. Width and id
inputs include extreme exponent and digit runs. The settings generator
builds typed trees with valid and invalid sequences, objects, numbers,
missing members, empty keys and nested paths. It compares normalized
typed results or full diagnostics. The reference is Rust's original
types, compiled only in the oracle. For invalid UTF-8 at a Rust str
boundary the reference is from_utf8 rejection.

The bypass check compiles the same forwarding loop with an early return
before the K call. The unmodified forwarding path must match every
committed answer. Skipping each distinct writer in turn must produce a
specific byte mismatch. Closure mutation tests select the writer's full
transitive set of K helpers and matching committed cases. Every unchanged
closure must pass. See mutation-results.tsv and mutation-survivors.tsv for
the sampled sites and the rationale for equivalent edits. These samples
do not exhaust all source mutations. A passing replay cannot establish
browser behavior or make a failing Rust suite green.

The expensive operations are repeated plan packing, retained source
snapshots, per-call scratch, repeated linear scans and calls into sibling
Rust APIs. The linked diagnostic trace also charges file I/O to this
harness. It is unsuitable for benchmarking. The paired first-acceptance
workload starts with a valid Rust String. K checks UTF-8 and crosses an
ABI at each insertion. Use the raw pairs and process RSS for this one
workload only. There is no whole-application performance claim.

The standalone sanitizer is the unchanged copy from 0b618a2e6.
The lead merge at 0b618a2e6 changed a private membership test for
dynamic SVG and MathML. None of the three imported history helpers
calls it. I rebuilt the combined module using the updated provider.
The earlier standalone build from 74a884c05 also matched the adapter
vectors and the wasm32 replay. The new shared types are additive.

On the shared machine the diagnostic call trace grew to hundreds of
megabytes. The adapter now counts completed writer calls locally and
appends counts on thread exit. The reader totals the records in one
pass. I checked those counts against each of the vector rows using
the real dispatcher. The split policy uses the width, ownership and
literal modal flag from one K site response per node. The oracle still
calls the original Rust predicates. The comparison keeps the raw
diagnostics and ignores
only panic thread numbers, temporary path names, loopback ports and
test-runner times when comparing failure text. The dependent counts
lines directly in Rust files replaced in the adapter tree. That metric
is expected to change even if the generated JavaScript is identical.

## Integration on compiler 335a4d45

The two full suites shared 51 failures. One normalized failure message
differed in the size of the Rust routes source after adapter substitution.
The additional linked failure was a TextColor refusal on a design-mode
pair in the mechanism matrix. Each invocation visits the same 2,701
inputs and rewrites the same temporary app. The test writes app.forma
for the design pairs. On separate invocations the failing companion
mechanism changed, and a successful linked invocation checked 6,486
documents. The original failure remains in evidence.json. The repetitions
are diagnostic only. The cause is unresolved.

A successful publication is weaker evidence than identical bytes. The
stock control now repeats both ignored routed batches and compares
relative paths and file hashes, including provenance and page assets,
then compares the batch, home actions and journey answers byte for byte.
All 313 published files matched. The phase answering journeys exercises
the Rust engine. Browser-observed history, focus and accepted DOM state
remain unverified.

## Audit round 2 on compiler 3214567e

This section is the author's assessment. No independent review was
run. The brief for this lane forbids other agents and reviewers, so
the Astra, Fable and Neon seats were not asked.

[observed] Sampled mutation under-counts unguarded code. The audit
found 5 survivors among its 10 hand edits. The seed-7 sample (6 to
12 edits a file) had passed. Trying every condition edit kmutate
generates in the eight files edited this round turned up 58 survivors
among 1,155 edits. They fell into three groups:

* Guards on words only the adapter makes: counts that overflow the
  word list, spans past the data, out-of-range parents. Unit tests in
  oracle/extra.lsrk pin each refusal.
* Output branches no fixture reached: route guards, two identity
  queries, a policy repeated for one route, route names that need
  inline-script escaping, an origin of slashes only, nested tab lists,
  authored inert bindings, container units and a zero minimum width.
  These came from Rust. Most of them came from cloning a compiled plan
  and editing its rows, which reaches inputs that source cannot express.
* Equivalent edits (40, each with a reason in mutation-survivors.tsv).
  Most are a `<` that becomes `<=` against a value that is never zero,
  or a check repeated by an earlier guard.

[observed] A K slice length is a u32, while Rust strings are not
bounded that way. Every writer whose input can reach 4 GiB needed a
second, part-wise protocol (wide.lsrk, script_parts.lsrk; about 200
lines of K and 150 lines of adapter). Each protocol carries scanner
state across parts and holds back a possible match or UTF-8 scalar at
each part boundary. The empty needle needed its own seek mode.
[inferred] A u64 length, or a streamed slice type with a carry and
lookahead contract checked by the compiler, would remove most of this
code. Language change candidate.

[observed] Rust's u32 addition in route_split.rs wraps or panics
depending on overflow-checks. K offers `+%` (wrapping) and `+`
(trapping), both fixed at compile time. K now receives the build's
setting as a bit, refuses with -5, and the adapter performs the
overflowing add itself so its own build decides. [inferred] An operator
whose overflow follows a build-wide setting that the host passes at
link time would express this directly. Language change candidate.

[observed] Authoring friction this round: a `let` view holds its
shared lock to the end of the function (LSR1003). An arena cannot be
declared inside a loop body (LSR1005). `out` is reserved. A test
helper with a loop that calls exports failed the Lean cutpoint check
until its loop body moved into a helper that edits fixed state.
Reproducers are in BLOCKERS.md.

[observed] Correctness: no K answer differs from Rust on any committed
vector, generated input or 2^32-byte input. The empty-needle refusal
(-3 where Rust never returns) remains the only documented divergence.
The split-sum panic is now a recorded Rust result that K reproduces.

[observed] Cost: the first-acceptance measurement in baseline.txt is
unchanged and was not repeated: K 68.48 ms, Rust 3.95 ms for 10,000
insertions, with similar peak RSS. The streamed forms copy ranges in
the adapter. Their cost was not measured. Rust stays in place: this
round adds no evidence of parity.

[observed] The host still lends the plan, bytecode reader, runtime
snapshot, sibling services and typed return objects (README.md).

[observed] The settings_shape sweep (326 edits) found 18 more
survivors, all guards or branches no input reached: Rust versions as
digit strings, past u32 by one digit, or containing a zero digit; a
two-field Slot array; Debug escapes of CR and backslash; and K words
the adapter never sends. 42 Rust vectors and four K tests refuse them;
three are equivalent. All nine swept files are now complete: 1,434
refused, 44 equivalent, 6 timeouts, no survivor.

Weak evidence: exhaustive sweeps cover only the condition class and
only nine files. Eight of their records predate the final vectors and
were carried forward, not rerun. Arithmetic and constant edits are
covered only by the seed-7 sample. Browser behaviour is unverified.
One test, every_mechanism_and_pair_publishes, fails intermittently.
The linked suite failed it in two of three full runs on 3214567e,
including the last, so that check fails its comparison. Run alone it
failed 3 of 19 times linked and 0 of 19 times stock. Stock fails the
same assertion elsewhere (2 of 6 in round 1, once on 2026-12-15). The
cause is unresolved, so the gate reports it as a difference.
