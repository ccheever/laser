# JSON in base 006

Use 006 radix, pull, ignore and json as a set. All three JSON readers
use base_hex4_strict for escape digits. Earlier readers paired with
006 radix would accept a leading plus. The writers use the original
one-word-per-byte tape. They merge sorted runs of decoded keys at each
closing brace. Already ascending keys need one scan. Equal keys keep
the last value, including a value spelled with different escapes.

The [typed fixture](oracle/typed.lsrk) demonstrates the state transitions
for one discarded key followed by a known integer. It expects this
particular shape. A general visitor must dispatch by the decoded key.
Do not validate as Value before running a typed visitor. For example,
a discarded array nested 200 levels is valid in a typed object. A
Value parser refuses the same object at its 128th opening delimiter.

The oracle is serde_json 1.0.157 with default features, reading **bytes**
through `from_slice`. For a generic document the target is `Value`.
For a derived Rust type, use the source-order reader and the type’s
visitor rules below. Building a Value first discards duplicate names,
sorts keys and can reject fields the derive would ignore.

## Importing and reading

Copy pull.lsrk, text.lsrk and radix.lsrk from the same snapshot. Add
ignore.lsrk for discarded fields. Add json.lsrk, fields.lsrk and
number.lsrk to decode strings or write documents. Keep the filenames
together. The [import test](oracle/imports.lsrk) exercises the graph.

```text
from "pull.lsrk" import base_pull

pub fn example_valid(s: Slice[u8]) -> bool:
	facets no_gc, fuel
	var st: FixedArray[u32, 135]=fixed_new()
	while true:
		let event=base_pull(s:, edit state: st.as_mut_slice())
		if event==0: return true
		if event>=16: return false
	return false
```

The caller owns 135 zeroed u32s (540 bytes) and the immutable source.
Keep both through the last call. Start a new document with a fresh zeroed
state. No heap allocation or recursive descent. The 127 open-container
slots reproduce the default recursion limit. Opening the 128th fails
even if that container is empty. An event is provisional until the
root is complete **and event 0 has been read**. A suffix can still fail.

| Result | Meaning |
| --- | --- |
| 0 | Complete, including trailing JSON whitespace |
| 1, 2 | Open and close array |
| 3, 4 | Open and close object |
| 5, 6 | Key and string value, including quotes |
| 7, 8, 12 | Null, true and false |
| 9 | Nonnegative u64 integer |
| 10 | Negative i64 integer, two’s-complement bits |
| 11 | Finite f64, including negative zero |
| 16–35 | Terminal parse error |
| 36 | Bad reader storage or invalid caller state |

For a successful event use `st[3]..st[4]` as a half-open byte range.
Punctuation events span one byte. Colons, commas and whitespace do not
produce events. `st[0]` is the exclusive cursor and `st[1]` the current
depth after the event. Read number bits as
`as_u64(st[5])|(as_u64(st[6])<<32)` only for tags 9–11.
`st[7]` holds a terminal parse error. Phase and stack are internal.
Repeat calls after success or error return the same terminal status.

For a single number use
`base_read_number(s: s, start: at, edit state: words)` with at least
eight u32s. Start **on** a digit or minus. The call scans a prefix,
leaving a delimiter or suffix untouched. Check the cursor before assuming
the entire slice was a number. Use base_pull for a document. Do not use
the Rust FromStr parser for serde_json numbers. The default parser
retains a bounded u64 significand, uses decimal exponent scaling, and
can round differently from correctly rounded FromStr. Values beyond u64
or below i64::MIN can become floats. The token `-0` is f64 negative zero.
For a typed integer accept integer tags only, checking sign and range.
For typed f64, widen integer tags numerically and reinterpret tag 11 as
bits. An i128/u128 target uses a different serde_json integer visitor.

For keys and string values call
`base_unquote(s: s, start: st[3], edit next: next, edit dst: bytes)`.
Use one u32 for next and a disjoint byte destination. The source span
length minus two always suffices. Publish the returned number of bytes
only on success, with `next[0]==st[4]`. A high surrogate needs a low
surrogate. Lone surrogates, bad escapes, raw control bytes and malformed
UTF-8 fail. The reader delays UTF-8 rejection until it sees a closing
quote, just as the slice reader does. An escape error can take precedence.

## Errors

For 16–35 the cursor in st[0] is a byte count from the start of the
slice. It equals the offset following the last LF before serde_json’s
reported line, plus its byte column. At EOF it is the input length.
It is **not** always a zero-based index to dereference. For example
`[1,]` fails at cursor 4. `[1` fails at 2. For invalid UTF-8 after
escapes the reported column reflects decoded length, matching the
library’s approximate position. Codes 16–19 are Category::Eof and
20–35 are Category::Syntax. Schema errors belong to the typed visitor.

| Code | Reason | Code | Reason |
| --- | --- | --- | --- |
| 16 | EOF in list | 26 | Invalid number |
| 17 | EOF in object | 27 | Number out of range |
| 18 | EOF in string | 28 | Invalid Unicode code point |
| 19 | EOF in value | 29 | Control character in string |
| 20 | Expected colon | 30 | Key must be a string |
| 21 | Expected list comma or end | 31 | Lone surrogate in hex escape |
| 22 | Expected object comma or end | 32 | Trailing comma |
| 23 | Expected ident | 33 | Trailing characters |
| 24 | Expected value | 34 | Unexpected end of hex escape |
| 25 | Invalid escape | 35 | Recursion limit exceeded |

See [the precise error labels and offset conversion](oracle/pull_cases.rs).
I/O errors are outside a slice reader. Storage refusal is separate from
input rejection.

## Mapping serde derives

Use one visitor per type. Keep field presence separate from the stored
value, and keep the original byte ranges until the entire visitor
succeeds. The examples below follow the [executable derive
probes](oracle/forms.rs). They cover ordinary owned types and the
attributes shown. Generic code cannot infer custom Deserialize,
deserialize_with, borrowed-string constraints or a crate’s feature flags.
Replay the actual type in the consuming lane.

### Named structs

* For event 3, read event 5 or 4. Decode each key before lookup.
  Track one seen bit per field, shared by every alias. A second
  occurrence of a known field is an error even if the first value was
  null. For a known key pull one value and run its visitor, then resume
  the object loop. Apply missing-field rules on 4.
* On an unknown key the ordinary derive calls IgnoredAny. Immediately
  after event 5 call
  `base_skip_field(s: s, edit state: st.as_mut_slice(), edit stack: scratch)`.
  A nonnegative end consumes that field and the next pull resumes at
  the comma or brace. Supply one scratch byte per open skipped container.
  A slice as long as the remaining input is sufficient. On -1 retry
  with more room, on -2 reject. Both leave the reader state unchanged.
  For a standalone ignored value call
  `base_ignore(s: s, start: at, edit stack: scratch)` and check the
  remaining delimiter yourself. Ignoring checks escape and number
  syntax but skips magnitude, surrogate pairing and raw UTF-8 validation
  within the discarded value. Its stack is independent of the 127-frame
  Value limit. Unknown fields can repeat.
* For event 1, consume fields in declaration order until event 2.
  Require every positional element except those with an applicable
  default. Reject extra elements. For `Named { id: u8, opt: Option<u8> }`,
  `{"id":1}`, `{"id":1,"unused":1e400}` and `[1,null]` pass.
  `[1]`, `[1,null,3]` and `{"id":1,"\u0069d":2}` fail. The last
  example denotes two spellings of the same decoded key.

### Tuple structs, newtypes and units

A tuple struct with two or more fields requires event 1, the declared
elements in order and event 2. Reject surplus elements and missing
non-default elements. `Pair(u8,bool)` reads `[1,true]`. A one-field
newtype `New(u8)` reads `1` directly. A unit struct `struct Unit;`
reads null. Keep a zero-field tuple and an empty named struct distinct
from a unit struct.

### Externally tagged enums

An event 6 containing a decoded unit variant name is valid. Also accept
a one-member object. Decode its key as the variant name and dispatch
on the value. A unit payload must be null. A newtype payload runs its
inner visitor, a tuple payload uses an array, and a struct variant uses
the map or positional rules. Then require event 4 immediately. Reject
unknown variants unless the actual derive provides a catch-all.

For the probe enum all of `"Variant"`, `{"Variant":null}`,
`{"N":1}`, `{"T":[1,true]}`, `{"S":{"id":2}}` and `{"S":[2]}`
pass. Reject `{"Variant":{}}`, `{"N":[1]}` and any second member.
A string alone cannot supply a required payload.

### Internally tagged enums

For `#[serde(tag="kind")]` buffer the ordered fields as typed content
or source ranges with decoded keys. The tag can occur anywhere.
Require it exactly once. Dispatch on its decoded value with that pair
removed. Preserve other duplicates and run the selected struct or
newtype visitor. Unit variants consume the remaining content. The
buffering step deserializes even extra values, so `1e400` in an extra
field can fail here. Do not run the unknown-field fast path during
buffering. Tuple variants are unsupported by this derive.

The pinned TaggedContentVisitor also accepts an array with the tag
first and the remaining sequence as payload. For example `["S",1]`
matches `{"id":1,"kind":"S"}` for the probe struct variant. Reject a
missing, duplicate or unrecognized tag. Treat the buffered content as
a sequence or map according to its original shape.

### Field attributes

| Form | Reader rule |
| --- | --- |
| Option | Explicit event 7 is None. Otherwise run the inner visitor on the same event. A missing ordinary map field of Option type is None. A missing positional element still needs a default. |
| default | Apply the field default or default function only on absence. A container default provides missing members. Explicit null still runs the field visitor. |
| rename | Match the deserialization name after decoding. Accept the old spelling only when declared as an alias. Serialization-only rename does not affect matching. Apply rename_all before building the lookup. |
| deny_unknown_fields | Refuse the first unmatched key instead of skipping. Keep duplicate checks and positional struct support. |
| flatten | Require a map. Dispatch direct fields first. Preserve unmatched key/value content in order, then run flattened visitors in declaration order over the remaining entries. A flattened struct claims matching fields and applies its own duplicate and missing rules. A flattened map sees remaining entries. Use serde’s buffered Content semantics, including numeric range checks. Do not combine flatten with deny_unknown_fields as a portable contract. |

When writing a **derived type**, preserve its serializer’s declaration
order, renamed fields, tuple shape and omission predicates. A Value
writer cannot infer these. In particular, never round-trip duplicate
input keys through a sorted map before a derive visitor.

## Writing Value

```text
base_json(s: s, edit tape: tape, edit dst: dst)
base_json_pretty(s: s, edit tape: tape, edit dst: dst)
```

Supply at least s.len u32 tape words and a separate byte destination.
These calls parse the source as Value and serialize that same value
with to_vec or to_vec_pretty. The last duplicate key wins. Object keys
sort by decoded text. Pretty output uses two spaces per level and no
trailing newline. Empty containers stay on one line. Both calls return
length, -1 for insufficient storage or -2 for invalid JSON. Discard
unfinished output. Writers use the pull parser before publication and
revisit only live values. For standalone strings use base_quote.
