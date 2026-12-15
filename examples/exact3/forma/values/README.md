# Forma value operations

Run `./values/check.sh` from the Forma root. It builds the production
library with core, generates typed vectors from the pinned Rust sources,
compares them with [the committed rows](oracle/values.txt), replays them
on all three Laser test builds, tests the targeted faults, runs Wasm
under Node and compares the two Cargo suites. See [coverage](coverage.csv)
and [evidence](evidence.json) for the last verified checkpoint.
`./values/check.sh audit` runs the independent seed-1 native campaign.
It tries 40 mutants per implementation file or all sites if fewer.
The [survivor table](mutation-survivors.tsv) explains equivalent changes.

## Ownership

| Module | K owns | Borrowed inputs and results |
|---|---|---|
| css | Tokenization, tree shape, diagnostics, byte and depth limits | UTF-8 in, ordered item tape or refusal out |
| measure, quantity, value | Kind names, dimensions, arithmetic precedence, units, bounds, inference and value projections | Parsed items, resolver replies, typed value or error |
| residual | Construction, simplification, extrema, rendering, ordered base reads and evaluation | Preorder terms and host callback responses |
| family, typeface | Quoting, stack grammar, sizes, leading, weights, styles and longhands | Vocabulary and named token requests |
| motion | Duration and easing syntax, transition validation and inference | Duration or spelling, including token aliases |
| shadow, shadow_fold, shadow_view | Member boundaries, inference, tuple grammar, size and blur validation, base order and column folding | Typed CSS items, colour handles, numeric and name replies |
| tokens | Descriptor tags, token keys and font fields | Caller table indices for borrowed names and optional values |

The caller lends result bytes and work arrays. K advances their cursors
and determines every refusal and successful length. A short loan returns
u32::MAX. The adapter grows the storage and replays with the same reply
prefix. A pending request is answered once. Results are published only on
completion. The adapters restore Rust types, borrowed names, and opaque
colours and call the requested dependencies. A request that fails returns
the original dependency error. Rust supplies the existing reference guard
until the check group lands. The type of a named colour and its rendering
remain with the color group. Rust's const token API remains in the
integrated build because const evaluation rejects calls through the ABI.

The expression machine keeps an explicit operator frame per nested call.
The caller lends 260 u32 words for up to 32 frames and four cursor
fields. On a request K leaves completed operands in the pool. The
caller appends one reply and returns the same loans to K. On shortage
the adapter clears the frames, grows storage and supplies all earlier
replies again. K resumes the expression at the first unread reply.
The replay drives this same entry one response at a time.
A residual stores subtree byte lengths, atom tags, coefficients and name
bytes. K can walk it iteratively and return base offsets into a pinned
input. The first-use order matters both for evaluation and for dependency
tracking. A quantity request can nest a guard, a base lookup and a named
lookup. The example uses forwarding observers to record those calls and
tests every prefix. The shadow observer delegates at the quantity and
colour boundaries so that nested requests are counted by their owners.
None of the Cargo test bodies is instrumented.

## Evidence boundaries

Each vector holds an operation number, input bytes, reply bytes and output
bytes, each variable field prefixed by a little-endian u32. Numerics use
IEEE payloads including signed zero. Operations whose Rust contract
rejects or replaces a NaN compare that contracted result. There is no
comparison of a generated NaN's sign or payload. The duration provider
uses the pinned motion implementation. The list of copied dependencies
and selected roots is in [PROVIDERS](PROVIDERS).

The four parity tests run in the original integration binary. The
differential reader also extracts the 24 colour literal inputs and the
two mixed-case easing spellings, and reads values in the corpus. Parity
through this group covers the K readers and projections used by those
tests. The kernel's own parser remains the test's external judge.

Scaffolding is excluded from coverage. The Rust adapter files and four
shared projection files total 709 lines, plus the shared residual packet
encoder. Some projections are included in more than one scratch module.
Replaying long response prefixes costs extra work, and the calls allocate
Rust vectors at the API boundary. The core benchmark does not measure it.

## Interface

* `forma_css` parses with op 0. Ops 1, 2 and 3 implement limit,
  byte-only and refusal-id checks. A u32 id precedes the result.
  A zero id publishes a sequence of item tags in Rust order. Strings
  have a little-endian length. Numbers carry little-endian binary64
  bits. Function arguments are separated by 9 and closed by 10 or
  11 for no arguments. The close is followed by the original text.
  Nonzero ids publish the error bytes. A return of u32 max discards
  an unfinished tape. K owns depth, cursor, tags, failure and output
  order. Rust lends the byte buffer and reconstructs Item values.
* `forma_motion` takes the item's tag, scalar bits, name and original
  call. The operations are keyword lookup, inference, duration and
  easing. Status 3 requests the exact name from the existing checker.
  K resumes with the typed answer and owns validation and diagnostics.
  The adapter interns the finite set of static keyword results.
* `forma_family_names` validates and normalizes compiled family lists.
  `forma_shadow_split` publishes byte offsets of trimmed members.
  `forma_kind_name`, `forma_kind_parse` and `forma_number` publish
  canonical names, tags and shortest CSS numbers.
  Number spelling maps either zero to 0 by the public CSS rule.
  Numeric payloads compare by bits including signed zero. A computed
  NaN is compared by class.

## Residual lengths and typed constants

`forma_residual` uses length-delimited nodes. Each has a u32 extent,
a u32 tag and an f64 word. A sum holds its px and terms. Each term
holds its coefficient and either the bytes of a base or a list of
sums. K validates every extent before traversal, keeps first occurrence
order, computes cancellations and walks picks and clamps without
recursion. The borrowed work space holds four u64 words per node.
A fold requests one base offset at a time. The adapter supplies the
observed answers in order, forwarding missing bases explicitly.

`forma_tokens_token_new` carries the marker and caller's name id.
`forma_tokens_font` projects a font with explicit optional field ids.
The Rust surface has a const constructor used by generated declarations.
Rust rejects a call to a foreign function from its const body with
E0015. The Rust constructor stays in place and this file cannot get
integrated credit through that API.

## Type and family resolution

`forma_typeface` folds a type or family, infers the kind, renders CSS
and projects ordered longhand names. A three or four in the first
word requests a token or vocabulary lookup respectively. The reader
consumes the answer sequence and stops at the next request. The
adapter invokes each callback once. The reference records every prefix
and the next requested key. K must agree on the request, the final
typed payload or diagnostic and, for successful types, both renderings.

## Mutation execution

The group check gives every fault a distinct name. Related builds share
the immutable vector data. Each generated function uses an independent
copy of the changed code and all callers on paths to a test. Each must
find a disagreement on every arm after the unmodified control succeeds.
The two-argument clamp mutant reaches a bounds trap before it can return
a comparison. It runs as a separate full replay. The check requires a
test failure and a result for every test on all three arms. A compile
error fails the check.
