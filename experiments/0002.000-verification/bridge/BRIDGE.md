# Integer codec source bridge

[observed] This experiment translates the selected integer paths in
`examples/key_encoder/codec.lsr` through the repository's actual `laser-syntax`
parser and `laser-sema` checker. It adds no production compiler feature or gate.
Its scope follows [LLP 0002.000 §6.2](../../../llp/0002.000-cheaper-formal-verification.research.md#62-baselines-edits-and-measurements).

Build and extract from the repository root:

```sh
cargo build --manifest-path experiments/0002.000-verification/bridge/Cargo.toml
python3 experiments/0002.000-verification/bridge/extract.py examples/key_encoder/codec.lsr
cargo test --manifest-path experiments/0002.000-verification/bridge/Cargo.toml
```

[observed] The standalone crate declares its own workspace and uses only three
local Rust dependencies (`laser-core`, `laser-syntax`, `laser-sema`), with zero
external Rust crates. Python uses only its standard library. The extractor
writes one JSON object to stdout on success; unsupported extraction exits 2,
writes its diagnostic to stderr, and emits no JSON. Build the binary before
using the Python wrapper; the wrapper does not rebuild it implicitly.

[observed] The wrapper reads the source once, sends those exact UTF-8 bytes to
the binary's `SOURCE --stdin` entry point, and adds their SHA256 to `source`.
The Rust binary can also read `SOURCE` directly, but its output alone has no
cryptographic source hash. Source hashing does not establish translation
correctness or detect changes to the bridge itself; the experiment's artifact
binding must include the translator, path dependencies, and proof scripts.

The `laser-codec-integer-ir-v1` interface is:

- `source`: path, byte count, `sha256`, and `hash_bound_externally`.
- `encode`: source-derived tag, `tag_expr`, literal range bounds and their
  types, `shift`, `byte`, `emit`, validated operation order, selected byte span,
  and normalized parameter types.
- `decode`: source-derived selected tag, remaining-length check, `high`, signed
  accumulator `init`, literal range bounds, accumulator `step`, cursor changes,
  operation order, the validated outer cursor/tag/return envelope, selected
  byte span, and parameter types.
- `expression_nodes`: every translated expression's role, JSON-tree index
  path, parser node ID, byte span, and actual semantic type. Spans and IDs are
  source-local observations, not stable identities.
- `scope` and `trust`: explicit limits carried with every extracted term.

[observed] Expressions are arrays: `["int", n]`, `["var", name]`,
`["binary", op, lhs, rhs]`, `["cast", type, expr]`,
`["if", condition, then, else]`, `["index", input, index]`, and
`["len", input]`. Array indices in `expression_nodes.path` locate the actual
operand: binary 2/3, cast 2, conditional 1/2/3, index 1/2, and length 1.
Local bindings normalize to `n`, `i`, `shift`, `byte`, `high`, `input`, and
`offset`. Bound renaming does not change the kernels. Arithmetic reassociation
retains the new tree, rather than silently replacing it with a known formula.

[observed] The bridge checks exact runtime parameter, enum-payload, and return
types; explicit effects; allowed inert attributes; unique declarations; no
imports or extra items; the outer encoder iteration and enum match; and the
outer decoder initialization, while condition, tag read/advance, match, and
successful return. Match guards, shadowed selected bindings, labels, and
extra statements fail extraction. Every statement of the selected encoder and
decoder branches and loop bodies is accounted for in its original order.
Other enum/tag arm bodies are typechecked but neither translated nor claimed.

[observed] The supported numeric-expression fragment admits `+`, `-`, `*`,
`>>`, `&`, `^`, comparisons, checked `i64`/`u8` casts, expression conditionals
with exactly one expression in each branch, input indexing, and input length.
It accepts literal bounds and literals up to `u32::MAX`. Calls, arbitrary
methods, expression blocks, mutation inside expressions, early exits,
additional checks, and altered selected statement shapes are unsupported.
Unsupported syntax is rejected, never erased. Loop bounds and arithmetic
constants are extracted from source; changing them changes IR or is rejected.

[observed] The initial six focused tests passed. They check the original typed terms,
renaming of ten bound identifiers, the reassociation `(7-i)*8` to `56-i*8`,
a reversed byte-order shift, inserted effects/unmodeled control, and selected
signature/envelope changes. CLI fixtures independently show renaming preserves
normalized kernels, reassociation and reversed order change the shift AST, and
an effectful block inserted into the shift expression exits 2 with empty stdout.
This is translation testing, not a proof of correspondence or of codec laws.

[observed] Timings from [raw/bridge/measurements.json](../raw/bridge/measurements.json)
on this local machine: a cold standalone debug build, including all three path
dependencies, took **5.311 s**; warm build **0.0386 s**; a focused-test rerun
**0.280 s**. Five successful warm extractions including Python startup, parsing,
semantic analysis, serialization, and SHA256 binding had median **0.09175 s**
and maximum **0.11808 s**. The first recorded original extraction took
**0.18788 s**. Each measured child command has its actual launch PID, arguments,
exit status, elapsed duration, stdout, and stderr recorded under `raw/bridge/`.
No remote hosts or persistent services were used. The setup/authoring interval
was approximately **7 minutes of agent wall time**, concurrent with other pilot
lanes; the launch time was approximate, so this is not a precise labor measure.

[observed] Pilot's [numbers.rs](../../../crates/laser-pilot/src/numbers.rs) checks
each arithmetic result in the operand's primitive range, checks shift counts,
uses signed arithmetic right shift, and checks casts through `checked` in
[eval/expr.rs](../../../crates/laser-pilot/src/eval/expr.rs). Actual extracted
encoder shift arithmetic is `i53` before its `i64` cast; decoder high-byte XOR
is `u8`; accumulator arithmetic is `i64`; cursor/length expressions use `size`.
Their ranges are defined in [types.rs](../../../crates/laser-sema/src/types.rs).
The proof interpretation must check all intermediates and conditional evaluation
paths, rather than replacing checked arithmetic with unrestricted integers.

[inferred] Any G01–G04 result obtained from this IR is a numeric model claim
about the eight-byte integer payload and fixed selected tag/order, conditional
on valid buffer offsets and successful allocation. The bridge observes the
truncation check but does not prove buffer safety, prefix framing, allocation
behavior, arbitrary aliases, or whole-list/whole-decoder traversal (G05–G08).
The parser, semantic type tables, bridge validation/JSON, Python source binding,
primitive interpretation, and their relationship to actual Pilot execution
remain trusted. A checked theorem over these terms is not a theorem that this
Rust/Python translator corresponds to Laser or that a shipped artifact is
correct. Independent Pilot comparisons and negative controls can expose
specific mismatches; they cannot close that trust gap.

[observed] Review-fix round 1 found a material cursor-normalization mismatch:
the bridge accepted `input[0]` in a selected numeric expression, while the
proof term used a payload-relative cursor. Actual Pilot execution reads tag
byte 0 in that edit. Direct numeric observations of the absolute source
`offset` had the same problem. The bridge now rejects every selected
`decode.high`/`decode.init`/`decode.step` input read except exact normalized
`input[offset]`, and rejects every `input`/`offset` occurrence outside that
canonical read. This also excludes input-length observations inside numeric
kernel terms. The ordinary bounds check and outer cursor envelope remain
visible separately. No absolute-cursor theorem was added.

[observed] The expanded nine-test suite passed after the fix. New source-based
regressions cover high-byte `input[0]`, loop-step `input[0]`, direct offset
arithmetic, and an offset-dependent conditional. All are rejected by the
bridge with empty stdout. Review-fix command results and timings are in
`raw/bridge/review-fix-1/`; original measurements above remain the initial
measurement record. The independent proof consumer also validates its
supported cursor/check fragment. Neither restriction proves correspondence.
