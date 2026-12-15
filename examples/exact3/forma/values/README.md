# Forma values

Run `./check.sh` with the tools and scratch directories described in the
[crate instructions](../README.md#reproduce). The reader uses the
[shared declarations](../types.lsrk) and the core providers first.
[JOIN.txt](JOIN.txt) gives the group order. The assembler selects the
dependencies of each named [provider](PROVIDERS) from unmodified K
sources. Plan's family predicate and Motion's transition reader are
from the tree at 95645d51. The reference Motion crate itself calls
libm 0.2.16. Its deterministic K implementation supplies that path.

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
  canonical names, tags and shortest CSS numbers. These substitutions
  leave the other evaluators in the respective Rust files in place.
  Number spelling maps either zero to 0 by the public CSS rule.
  Numeric payloads compare by bits including signed zero. A computed
  NaN is compared by class.

The vector harvest compiles a temporary example with the pinned source
modules and a child that can call private routines. It copies the CSS
module's own four test inputs and corpus assignments, and includes
boundary, malformed and generated inputs. On a short buffer K leaves
unpublished bytes and the adapter retries. See the [ledger](coverage.csv)
for the scope actually integrated.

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
