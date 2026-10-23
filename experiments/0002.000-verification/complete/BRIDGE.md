# COMPLETE source bridge

[observed] The separate `--complete` mode extends the isolated experiment's
Rust bridge. It does not change Laser or the v1 kernel extractor. The latest
validation records are [the bridge and initial oracle batch](raw/bridge-oracle-validation/validation.json)
and [the final nine-test oracle and primitive probes](raw/bridge-final-validation/validation.json).
Earlier evidence remains in place.

Run from the repository root:

```sh
cargo build --manifest-path experiments/0002.000-verification/bridge/Cargo.toml
python3 experiments/0002.000-verification/bridge/extract.py --complete examples/key_encoder/codec.lsr
```

[observed] The bridge parses with `laser-syntax`, checks the actual source
with `laser-sema`, validates the `Value` declaration, function signatures,
effect rows, integer-arm selectors, and enclosing dispatch. It emits every
supported statement in each selected branch in source order. It does not
require the original guard constant, payload index, cursor increment, number
of branch statements, or arithmetic formula. Changed values are emitted and
must face the original proof claims. Unsupported statements, calls, types,
expression blocks, buffer aliases, and shadowing fail extraction rather
than disappearing. Null, Bool, and String arm bodies are checked but are
outside this translation and proof claim.

[observed] Decoder indices remain absolute in the complete input. The exported
entry relation is `1 <= offset <= input.len()` and `input[offset - 1] == 2`,
after the source's tag read and advance. The envelope exports its actual
initial bindings, `while` condition, tag read, cursor advance, and completion.
The selected branch takes an arbitrary prior `values` prefix; initialization
to the empty list belongs to whole-function entry, not every branch entry.
The encoder takes an arbitrary preexisting output prefix and one selected
`Value.Int(n)` element of its input iteration.

[observed] Schema `laser-codec-integer-complete-ir-v1` uses recursive objects:

- Expressions carry `kind`, exact sema `type`, byte `span`, and their children.
  Kinds are `int` (decimal string), `bool`, `var` (normalized `binding`),
  `binary`, `unary`, `cast`, pure expression `if`, `len`, `index`, `value_int`,
  and envelope-only `empty_list`. A negative integer literal is one signed
  `int` node with `source_form: negative_literal`: Pilot checks it directly,
  without first evaluating the positive magnitude. This preserves `i64::MIN`.
- Statements carry `kind` and byte `span`. Kinds are `let`, `assign`, `if`,
  `for`, `push`, and `return_none`. Assignment retains its actual compound
  operator or JSON null. Loops retain typed start/end expressions, the exact
  binder type, inclusive/exclusive bound, and full body. An early return is a
  control-flow outcome, not a predicate attached to the arithmetic kernel.
- Bindings use checked sema declaration identities with lexical scope.
  Parameters and entry variables have fixed semantic roles (`n`, `out`,
  `values`, `input`, `offset`, `tag`); other bindings receive deterministic
  `e0...` or `d0...` names. Source renames preserve terms after removing spans.
- `integer_ranges` comes directly from `IntKind::range()`: `i53` is
  `[-9007199254740991,9007199254740991]`, `size` is
  `[0,9007199254740991]`, `i64` has its signed 64-bit bounds, and `u8` is
  `[0,255]`. Bounds and integer literals use strings to avoid JSON float loss.

[observed] The Python wrapper reads the source once, sends those exact bytes
on stdin, and binds them with SHA256. For COMPLETE only, `ir_sha256` hashes
the sorted compact JSON after inserting the source SHA and before inserting
the IR SHA itself. This detects accidental stale or changed artifacts;
the source translation and primitive interpretation remain trusted. It is
not a cryptographic attestation of extractor correctness.

[inferred] Proof consumers must preserve every typed intermediate, actual
short-circuit/branch order, failed bounds check, overflow/cast/shift check,
output append, and early `None`. Allocation and alias premises must be
stated by the theorem rather than supplied by omitted bridge terms. The
bridge's current scope records valid input storage, exclusively writable
output disjoint from the input, and a requirement for the consumer to state
host admission and fatal `HostAbort` outcomes. The consumer's fatal-abort model
is distinct from the ordinary branch transitions emitted here; this bridge
does not prove an allocator or a general heap model. The initial bridge-only
artifact predates that host-outcome clarification and is retained.

[observed] Seven COMPLETE regression tests cover exact statement/type export;
guard `9` and index `0` retention; additional scalar lets and early returns;
absolute cursor arithmetic; extra pushes and unsupported expression effects;
benign renames and reassociation; and fail-closed shadowing, buffer aliases,
unmodeled control, dispatch-envelope changes, and signed minimum literals.
The nine existing v1 tests
also pass. Re-extracting the frozen v1 original produces the identical JSON
value as `raw/final-checked/original.ir.json` (serialization whitespace differs).

## Independent Pilot branch oracle

[observed] `complete/pilot/` is a separate standalone Rust crate using the
existing `laser-core`, `laser-syntax`, `laser-sema`, and `laser-pilot` crates,
with zero external dependencies. It reads the actual source independently,
parses and checks it, locates the selected source AST blocks and their source
binding names, and runs those blocks through `Evaluator::with_env` and
`run_block`. It neither loads the exported IR nor imports the Python primitive
model. A fresh Pilot World executes each case; the checked Program is shared
across the batch. Environment cells use real Pilot Values and Places.

```sh
cargo build --manifest-path experiments/0002.000-verification/complete/pilot/Cargo.toml
experiments/0002.000-verification/complete/pilot/target/debug/complete-pilot-oracle examples/key_encoder/codec.lsr < cases.json
```

[observed] The stdin object is `{cases: [...]}`. An encoder case contains
`kind: encode`, a decimal-string `n`, and byte-array `output`. A decoder case
contains `kind: decode`, byte-array `input`, decimal-string `offset`, and a
prior `output` array. Prior Values use `{kind: Null}`, `{kind: Bool, value:
true}`, `{kind: Int, value: "-7"}`, or `{kind: String, value: "text"}`.
The response contains one result per case: `status` (`Continue`, `None`,
`Trap`), `trap`, `offset`, exact `output`, unchanged `input` for decoding,
and the actual trap `span`. Integers beyond byte values are decimal strings.

[observed] The oracle snapshots the arena immediately after the actual block
returns or traps, before scheduler cleanup. This retains cursor progress and
output appends that precede a trap even though Pilot has marked World invalid.
It reports exact poststate rather than synthesizing a successful return value.
It does not expose read/push traces or simulate host memory exhaustion. The
batch runner must bind the source file and binary dependencies in its evidence.

[observed] Nine oracle tests pass: append to an existing byte prefix; retain
heterogeneous prior Values at an absolute cursor; early `None`; encoder shift
trap with the pre-trap tag append retained; decoder bounds trap with cursor
progress retained; actual guard-9/index-0 source mutations; invalid harness and
source rejection; the direct signed-minimum literal; and actual `size`
primitives at host-length/cursor boundaries. The first cold test attempt had
six passes and one failure:
the test expected `E_BOUNDS`, while actual Pilot reports
`E_INDEX_OUT_OF_RANGE` (`eval/places.rs` and `heap.rs`). The expectation was
corrected from those implementations; no source or model was weakened.

[observed] `complete-pilot-oracle --primitive-probes` invokes actual
`Value::size(usize::MAX)` and `laser_pilot::numbers::integer` directly. On this
64-bit host, subtracting cursor `1` from that host length traps with
`E_OVERFLOW`; adding `1` to maximum `size` also traps; maximum `size` minus
`1` returns `9007199254740990`. The
[probe record](raw/bridge-final-validation/primitive-probes.json) includes
actual host width, exact operands, and `buffer_allocated: false`. These are
primitive observations without a giant-array allocation, not whole-decoder
executions on giant buffers.

## Measured work and unsuccessful attempts

[observed] This lane's first explicit clock capture was
`2026-10-23T21:44:17Z`; validation completed at
`2026-10-23T21:49:45.244498Z`, an elapsed interval of 328.244498 seconds.
This is agent wall time including reading, coordination, editing, failed
attempts, and validation, not human engineering hours or a CPU-time estimate.
Earlier work before that first clock capture is unmeasured. Review and later
proof integration are outside this interval and must be charged separately.

[observed] The actual failed attempts, retained here rather than omitted from
cost accounting, were:

| Command | Result | Repair |
| --- | --- | --- |
| `cargo test --manifest-path .../bridge/Cargo.toml` | exit 101, 0.420647 s; declared local test module absent | Added the planned colocated COMPLETE tests. |
| Same command | exit 101, 0.451800 s; attempted to call private sibling test helper | Kept a local identifier-renaming helper; v1 files unchanged. |
| Same command | exit 101, 1.393216 s; 10 passed, 5 failed | Corrected actual view-length intrinsic identity from `list.len` to `view.len`; list lengths still require `list.len`. |
| Same command | exit 101, 1.174758 s; 10 passed, 5 failed | Consulted sema's `assignment_target`: simple assignment resolution is on `path.id`. The bridge now consumes that checked resolution as well as expression resolutions. |
| `cargo fmt --manifest-path .../bridge/Cargo.toml -- --check` | exit 1, 0.180182 s | Formatted the new module and the new dispatch lines. |

[observed] The first successful full bridge test run took 1.068963 s
(15 passed). The captured final commands in `validation.json` all returned
zero: tests 2.638991 s, format 0.613892 s, build 2.174000 s, frozen v1
comparison 0.705201 s, and COMPLETE extraction plus independent source/IR
hash recomputation 0.439575 s. These individual wall times are observations;
they are not an isolated machine-performance benchmark.

[observed] Continued work through `2026-10-23T21:53:24.060066Z` added the
negative-literal correction, explicit host-outcome scope, and independent
Pilot oracle. This is another 218.815568 seconds after the initial validation,
547.060066 seconds total since the first clock capture. The oracle's first
cold compile reported 10.50 seconds; its failed seven-test run reported 0.13
seconds. After correcting the trap-code expectation, all seven tests passed.
The final captured batch records 16 bridge tests, seven oracle tests, format
checks for both crates, builds, COMPLETE extraction, and a three-case oracle
sample, all successful. Measured command wall times and exact logs are in
`raw/bridge-oracle-validation/`; later integration/review costs are additional.

[observed] Final direct-probe validation completed at
`2026-10-23T21:55:12.504446Z`, or 655.504446 seconds since the first clock
capture. Its nine-test oracle run took 0.491465 s, format check 0.235146 s,
and primitive-probe process 0.339039 s. The prior staged-source repository
gate, `npm run check`, passed in 8.86 s reported by the gate (9.283839 s
command wall time). Two documentation patches failed to match their expected
context and were reapplied after reading the file; no file changed during
those unsuccessful attempts. No human labor time or token/CPU estimate is
invented. Root integration, independent review, and later repairs remain
separate costs.

[observed] Final staged-source `npm run check` passed with 7.452505 seconds
command wall time, finishing `2026-10-23T21:56:01.504309Z`. This final validation
checkpoint is 704.504309 seconds after the first explicit clock capture and
includes the documentation/patch repairs and primitive-probe follow-up.
`raw/bridge-final-validation/repository-check.json` records that command and
SHA256 identities of 135 oracle/dependency source and Cargo files. No
production file was edited in this lane.
