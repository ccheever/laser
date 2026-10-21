# i2-json delivery report

[observed] Read `.lane/common.md` and `.lane/brief.md` in order. The requested
`.lane/addendum-pass2.md` is absent; no matching addendum exists in this
worktree. Work stayed on `i2-json`, without agents, other worktrees, branch
changes, or external crates. No existing corpus/example/CLI file was modified.
Implementation commit: `d5e9947`; the final commit adds the package, fixtures,
additional regressions, nominal-dispatch correction, and this report.

## Verification

[observed] Passing commands:

- `cargo fmt -p laser-pilot -p laser-sema -- --check`.
- `cargo build --workspace`.
- `cargo test -p laser-pilot -p laser-sema`: 123 Pilot and 134 checker tests.
- `./target/debug/laser test examples/data_module`: six passed, zero errors.
- `./target/debug/laser run examples/data_module --records <temporary-path>`:
  stdout is exactly the compact Article object followed by a newline.
- The existing `laser_cli::conformance::run_directory` on
  `tests/conformance/json`: seven passed, zero unverified, zero failures.
  Called from a temporary Rust executable linked against
  `target/debug/liblaser_cli.rlib`; no runner or permanent script was added.
- `npm run check`: caps, all 22 caps regressions, issues, and LLP validation.
- `git diff --check` and `git diff --cached --check`.

[observed] `cargo test --workspace --no-fail-fast` retains the 19 CLI/corpus
failures anticipated by the coordination brief. The five failing targets are
`laser-cli --lib` (4), `--test cli` (5), `--test conformance` (2),
`--test iteration2` (2), and `--test session` (6). Core, syntax, sema, and
Pilot pass. These failures concern the inherited subscription/fake/session,
retention, query, and golden migrations. No file owned by the corpus lane
was changed. The revised lane Done criterion is met; the workspace as a
whole is not green.

## Delivered behavior and D.3 coverage

[observed] Untyped JSON uses strict RFC 8259 grammar, scalar UTF-8 strings,
ordered object members, and exact number lexemes. Tests reject comments,
trailing commas, bad exponents, leading zeros, non-finite spellings, raw
controls, invalid escapes/UTF-8, and lone or invalid surrogate pairs. Printing
is compact, minimally escapes strings, and preserves all number lexemes and
member order. Parse/print/parse equality covers `1e400`, `-0`, `0.1`, integers
larger than 128 bits, astral strings, escaped surrogate pairs, duplicate
members, and nesting at 64 containers and one beyond it.

[observed] Defaults are 1 MiB and depth 64. The byte bound is checked before
the parser copies/decodes input or allocates heap nodes; a regression checks
that rejected input adds no heap slots. Depth is checked before entering each
container, including empty containers. Decimal-to-integer conversion does not
round through floating point, handles huge exponents without overflow, and
accepts exact fractional/exponent forms. Explicit `to_f64` uses Rust's nearest
double conversion, including infinity on overflow. Constructed invalid
Number lexemes are rejected by conversions and printing.

[observed] The typed walker now consumes checked `Tables` types, field order,
variant definitions, generic arguments, and newtype inners. It covers:

- Records in value, frozen, and object forms; closed shapes with paths for
  unknown, duplicate, missing, and nested members; fresh objects on decode.
- Tagged Option, nested `Some(None)`, Result, and user enums with unit,
  tuple, and named payloads, without colliding with a payload field `tag`.
- Canonical decimal-string i64/u64, checked i53/size/narrow integers,
  bytes/base64 with canonical padding validation, strings, bool, and unit.
- Finite f32/f64, direct f32 rounding, shortest round-trip spelling, signed
  zero, and non-finite rejection.
- Lists, tuples, fixed-array lengths, string-keyed maps, non-string-keyed
  maps, insertion-ordered hash maps, sets/hash sets, and Frozen payloads.
  Empty map representation follows its declared key type.
- Nested and generic derived records/enums, newtypes, refinement ingress
  through the checked constructor guard, and cycle rejection on encoding.
- Byte and Value conversions, owned decode, and region-bound decode with
  promotion and region accounting. Generic user wrappers and their function
  values retain codec instantiations, including across async suspension.
- Nominal identity even when a user type shadows `Frozen` or `Option`.

[observed] `examples/data_module` exports APP_ID, GRANTS, Article, Store,
DataError, answer, parse, and a runnable main. Its fake HTTP tests exercise
both article and articles, exact origin/method/path, typed round trips,
Shape for unknown response members, Inexact for favorites_count, BadOrigin,
HTTP statuses, network failure, arguments, and unknown sources. The separate
`uses_net` fixture proves missing provision is rejected statically.

[observed] All six runtime goldens were individually inspected: enforcement
records, root-resource open/close, task spawn/resume/end, zero reachable or
pending objects after drain, passing test, and summary. The record fixture
also pins region enter, promotion of 38 bytes, and exit accounting of 38
bytes. Each fixture note names those observations. The wire expectations
inside the tests are handwritten independently of the codec.

## Decisions and limitations

[inferred] D.3 leaves the exact tag spelling/payload layout open. Kept the
existing `{"tag":"Variant","payload":[...]}` convention, in declaration
order for named payload fields; unit variants omit payload and reject an
incoming payload. Both records and tagged unions are closed. Untyped objects
preserve duplicates; typed objects/maps reject them. Map uses key order;
HashMap retains input/insertion order. Paths use `$.field`, `[index]`, and
JSON-quoted bracket keys when a key is not an identifier. Missing/duplicate
members identify their own path.

[inferred] The brief's compact/minimal printing requirement governs lexical
normalization: whitespace and optional string escapes are normalized; exact
numeric tokens, string scalar values, member order, and duplicates survive.
The previous verbatim-source printing assertion was changed with that reason
in the test. Signed float zero is `-0`; decimal and exponent renderings use
the shorter round-trip spelling, choosing decimal on a tie. Overflowing
finite-float ingress is Shape; integer range failures are Inexact.

[observed] The prelude cannot express the requested `Err(JsonError.Shape)`
from encoding: `encode` returns `()` and `to_value` returns Value. Their
signatures remain unchanged. Non-finite/cyclic encoding therefore traps with
existing E_TYPE_MISMATCH and a `JsonError.Shape` path/reason before appending
bytes. Returning a recoverable encode error requires an orchestrator-approved
prelude/checker signature change. No LANE-STUB was added.

[inferred] Schema eligibility includes data records in every form because
D.3 specifies records and the required unmarked portable Article is an object.
Encoding copies its current fields; object identity is not a wire property.
Resources, capabilities, callbacks, views, and non-Schema members remain
ineligible. Fixed arrays are accepted as codec types; broader fixed-array
expression operations were not added.

[observed] The requested borrowed `args: List<Value>` on async answer fails
v0's conservative view-across-await check. The example uses `own args`;
return type, effect row, and `uses net` match the requested seam. parse takes
`(source: string, body: bytes)` because the worked example gives no parse
signature. Store carries the API path prefix. Fake responses are direct
Article/List<Article> values; live RealWorld envelopes and secret persistence
are outside this slice. Pilot's inherited host HTTP adapter reports Failed;
main uses local input and the fake tests cover the HTTP path.

[observed] Custom wire-name/omission/open-record attributes have no checked
metadata in this subset and are not implemented. Explicit limits above depth
512 retain the runtime's defensive ceiling and return Limit beyond it. The
Limits signature exposes byte/depth bounds, not a separate work counter;
parser work is bounded by input bytes and nesting. Region accounting remains
Pilot's estimated-byte model, not a native allocator implementation.

## Interfaces, diagnostics, integration

[observed] No changes to `laser-core`, `ast.rs`, `tables.rs`, `types.rs`, or
`std/prelude.lsr`. Existing Ty::Array is now produced by the checker; array
containment, Schema eligibility, and relevant recursive checks visit its
element. Runtime `FutureKind::Function` adds `type_args: HashMap<DefId, Ty>`
so suspended generic codecs retain their checked instantiation. This is the
only public Pilot enum-field change. Evaluator codec context is private.

[observed] No new diagnostic codes. JsonError.Syntax, Limit, Shape, and
Inexact are values. The codec directly uses existing E_TYPE_MISMATCH,
E_UNSUPPORTED (missing checked instantiation), and E_REGION_ESCAPE; refinement
construction preserves E_REFINEMENT. E_OVERFLOW from integer checks is
translated to Inexact. Static eligibility uses E_MISSING_BOUND; the negative
provision fixture expects E_CAPABILITY_NOT_PROVIDED.

[observed] Complete production Pilot code inventory remains:
E_ACCESS_CONFLICT, E_ASSERT_FAILED, E_ASYNC_STALLED,
E_CAPABILITY_NOT_PROVIDED, E_CONTRACT, E_DIVIDE_BY_ZERO, E_DOMAIN_INVALID,
E_FORGED_CAPABILITY, E_HOLE_REACHED, E_INDEX_OUT_OF_RANGE,
E_ITER_INVALIDATED, E_NONEXHAUSTIVE_MATCH, E_OVERFLOW, E_REFINEMENT,
E_REGION_ESCAPE, E_RESOURCE_UNCLOSED, E_STACK_OVERFLOW, E_TYPE_MISMATCH,
E_UNREACHABLE, E_UNRESOLVED_NAME, E_UNSUPPORTED, E_UNWRAP_ERR,
E_UNWRAP_NONE, E_USE_AFTER_MOVE.

[observed] Integration needs no new why pages or prelude edits. Retain the
corpus lane's existing-file migrations and integrate these newly added JSON
and data-module directories. Scoped Rust formatting was used to leave other
lanes' files untouched. Governing context is the Draft root, empty foundation,
LLP 0001.000 D.3/D.4, LLP 0001.002 sections 13/17.3,
LLP 0001.018 sections 3.11/6/7.1, and standing LLP 0007 policies. No design
was promoted or new process apparatus added.
