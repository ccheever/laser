# Exchange

Run `./exchange/check.sh` from Forma with the environment described
in the parent README. The integrated build replaces the algorithms
in import/mod.rs, engine.rs, kinds.rs, landing.rs and reach.rs. Format
specific importers are callers of this layer. See GROUPS.tsv for their
separate ownership. The oracle and ABI bridge live in oracle/.

## Ownership

K reads CSS comments, selectors, rules, nested declarations and error
locations. It builds the JSON value tape with the shared base parser.
A borrowed tree from another API enters as a sequence of tagged values
with child ranges. K controls the order in which strings are visited.
Rust converts the value tape to the public serde_json representation.
The thread-local cache loans its byte pool and index to K. K decides
when to ask for a check and when to publish the answer.

The declaration reader works on a packet with declaration rows, name
order, themes and literal replies at offsets 0, 4, 8 and 12. K requests
one mapping per distinct variable. Each winning side has a slot in a
sparse table and each name has a memo for the current side. Rust calls
the supplied literal closure on K's request. A walk publishes a result
only after it has reached a literal, a refusal, a missing declaration
or a saved answer. The path limit is 256 links plus a possible final
literal. The component and failure walks run after all sides resolve.

The proposal packet extends the checker design. A zero pointer denotes
absence. A present string or list has a little-endian length followed
by bytes or absolute packet offsets. A proposed token uses the design
token fields for name, default, kind and branches.

| Offset | Contents |
| ---: | --- |
| 48 | Proposed tokens |
| 52 | Proposed axes and their values |
| 56 | Axis names owned by the importer |
| 60 | Existing offers and operation counts |
| 64 | Detached token for an identity-sensitive dial lookup |
| 68 | Edit validation replies by proposed token |
| 84 | Source names and their block labels for settlement |

The role index prefers exact names, then the editor's canonical role
spelling. A reachability loan contains the two name maps, paired nodes,
reverse edges and a reusable queue. The caller answers a predicate
once per distinct resolved pair. Unmentioned aliases stay absent.

## Checking and publication

K requests edit validation with encoded add-token operations. It finds
the colour dependencies of typed proposals and writes each joint check
as source text. A reply has diagnostic rows at offset 0, names and
inferred kinds at 4 and success at 8. K locates failed lines, removes
bad colours and typed proposals, and requests any next probe.

For landing, K issues a mask to discover the design's existing kinds
and requests the original check to distinguish old diagnostics. The
next requests project the new axes alone, then the active proposals,
then individual omissions when a design line fails. Each projection
uses the original design. An added branch identifies its source
proposal and branch index. A retained branch identifies the original
branch. K assigns source positions and selects whether the next check
omits one candidate or all its peers. It owns the work cell charges,
refusal graph, candidate set, message pool and final selection. The
adapter borrows the existing job's four cells for one K call at a time
so callbacks can use the same job. Rust executes the requested checks
through the earlier K adapters and materializes owned public results.

## Verification

The Rust example captures the original answers, including the requests
and replies for joint and landing checks. Each nonempty replay result
is tested with a byte missing and then at its exact length. The K-only
tests cover private continuation state, cache and workspace boundaries.
The full group check also compares generated CSS and JSON documents
against the original readers. The audit command is
`./exchange/check.sh audit`. Named module arguments run individual
samples. The collect mode validates each recorded line against the
current implementation before publishing the combined table.

The import_kinds comparison wraps each importer in a copy of the test
suite to record its arguments, vocabulary and full return value. The
unmodified test suite also runs independently. The skipped-binding
example has its own copy of the public and private modules. Its output
has to agree with stock before skipping any binding, then a default
answer from each exchange export in isolation has to change the
output or trigger an assertion. The example restores the bindings
before leaving the integrated workspace.

For the audit, probe-source constructs the same release program used
by mutate. If a module occurs verbatim once in the program, the audit
stores the source before and after it in the temporary directory.
Each kmutate copy inserts its local module between those two pieces.
This avoids copying unrelated crate fixtures on every invocation.
The full set of test calls runs on the control and each change up to
the first disagreement. A module transformed during assembly uses
the original join on each copy.

The CSS generator uses Rust strings, including escaped delimiters,
line breaks in comments, Unicode whitespace and a zero byte. It
compares the stripped bytes and the full declaration, context and
refusal sequence. Cases around the size and depth thresholds recur
throughout the run. The JSON generator compares the tree in traversal
order, including duplicate keys, decoded strings, number bits and
parse errors. The input types of both readers are Rust strings, so
ill-formed UTF-8 is outside these entry points. Escaped lone UTF-16
surrogates are inputs to the JSON reader. Its two diagnostic modes
differ by the public prefix. The fixed vectors also cover oversized
strings and keys, including which error wins.

The independent sample uses seed 1 and 40 changes in each of 24
modules. The 960 rows in oracle/mutation-audit.tsv comprise 950
detected changes and ten equivalents. Each equivalent has a source
location and a reason in mutation-survivors.tsv. No timeout counts
as a detection. Run `./exchange/check.sh audit recorded` to validate
the source lines, counts and explanations. The three-arm gate seeds
its own 136 changes separately and requires every one to be detected.
