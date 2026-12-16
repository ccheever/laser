# exact-num in Laser K

Experimental port of Exact3 fa6a2bcc. The Rust crate remains the reference.
The build joins the private helpers and exports in dependency order.
All records have a single definition in records.lsrk. All state is
per call. The caller owns input bytes, piece descriptors and destination storage.
K owns the working arrays, rounding, grammar, cursor and decision to publish.
The built-in API needs no heap or retained references. K plans append ranges and
argument slots. Rust invokes open `Piece` callbacks on the caller's String. That source row is partial.
Four source rows are complete and three Rust test files are replayed.

## Interface and ownership

| Rust public item | K entry or representation | Owner and result |
|---|---|---|
| parse_f64, parse_f32 | num_parse_f64, num_parse_f32 | K reads ASCII, returns NumDecimal with raw bits and status 0 on success. The low 32 bits hold binary32. |
| ParseFloatError, Display, Debug, Error, Clone, Eq | NumDecimal.status and num_error | K returns 1 for empty, 2 for invalid. Copy and compare the tag. K writes the diagnostic. There is no nested cause. |
| roundtrip_basis_points | num_roundtrip_basis_points | K returns NumPoints with present flag and signed value. |
| is_css_number | num_is_css_number | K returns a grammar decision. |
| css_f32, css_f64, css_percent | num_css_f32, num_css_f64, num_css_percent | K returns NumDecimal, status 0 for Some and 2 for None. |
| date, date::MONTHS, date::WEEKDAYS | date.lsrk, num_month, num_weekday | K stores English names and writes a zero-based selection. |
| date::civil | num_civil | K returns NumDate with year, month and day. |
| Shortest(f64), Shortest32(f32), Exponent(f64), Fixed(f64, usize), ShortestDebug(f64) | num_format with modes 0, 1, 2, 3, 4 respectively | Caller passes float bits by value and u32 fractional places. K owns digits and layout. Use mode 4 for both debug forms of ShortestDebug. |
| Derived Debug on the four Display wrappers | num_debug | K formats the named tuple, including alternate pretty printing. |
| js, push_js | num_js, num_push_js | K writes JavaScript text from binary64 bits, starting at zero or appending. |
| Piece, Piece::push_to | num_piece | K dispatches built-in tags. num_plan selects argument slots for host dispatch. |
| Piece for str, String, Rc<str>, shared references | tag 0, byte range in borrowed UTF-8 | Caller keeps storage alive. References use the same descriptor as the referent. |
| Piece for char, bool | tags 1, 2 | K validates and encodes a scalar or boolean. |
| Piece for u8, u16, u32, u64, usize | tag 3 | Caller widens to u64. K writes digits. |
| Piece for i32, i64, isize | tag 4 | Caller sign extends to i64 and passes its bits. K writes sign and digits. |
| Piece for Shortest, Shortest32 | tags 5, 6 | K formats the payload bits. |
| fill, text! | num_fill | K fills a fresh prefix from descriptors. This entry has rung 2 evidence. |
| fill_into, push_text! | num_fill_into | K appends descriptors to a prefix at rung 2. Both integrated fill APIs use num_plan and num_piece at rung 3. |

Lengths and indices fit u32. Input grammar accepts only ASCII, which
excludes invalid UTF-8. Templates and strings require UTF-8 validation.
Use round-to-nearest even with gradual underflow. Pass NaNs as integer
bits. Writers use an exclusive destination slice. Only consume a new
prefix on success. Discard unpublished output on an unexpected trap.

## Buffer contract

The signatures are in the K sources and the generated `$CARGO_TARGET_DIR/exact-num/num.h`.
Writers return a `NumWrite`. Status 0 publishes through the exclusive
end index. Status 1 requests a larger destination. In both cases
`needed` is the total u64 byte count including the old prefix. Status 2
rejects an invalid argument and reports zero bytes needed. On refusal
`end` stays at the previous cursor and `left` counts all unused capacity.
An out-of-bounds initial cursor resets the reported end to zero.
Bytes beyond the published prefix can change. Retry from the old
cursor with the same inputs. Appends validate the old prefix too.

Each argument to `num_fill` or `num_fill_into` consumes two u64 words,
tag then payload. For tag 0 pack `(offset << 32) | length` into the
payload, with both fields indexing the same UTF-8 blob. Tag 1 takes a
Unicode scalar, tag 2 takes 0 or 1. Integer and floating tags use
the bits in the table. An odd argument word count is invalid.
Missing and excess pieces follow release Rust. Missing pieces emit
nothing and excess pieces are ignored. Error text styles 0, 1 and 2
select Display, Debug and pretty Debug. Alignments 0, 1 and 2 select
left, right and center. Pass a Unicode fill scalar and use u32::MAX
to omit the precision limit.

## Open pieces

`num_plan` takes the template bytes, the argument count and an exclusive
slice of `NumAction` rows. K builds the entire sequence before dispatch.
Each row requests a push of the original template range `[start, end)`,
then a call to the zero-based `slot` unless it equals `u32::MAX`. K
preserves the separate pushes for escaped braces. A downstream callback
can observe the resulting capacity of the String. Missing arguments
produce no call and extra arguments never appear in the plan. At most
one row per pair of bytes plus the trailing range is needed. The
`NumWrite` fields count rows here. Retry status 1 with `needed` rows
before executing any request. Invalid UTF-8 gives status 2.

The Rust adapter lends storage for these rows, appends each requested
slice and invokes exactly the requested trait object on the caller's
String. A caller may inspect, shorten or clear the String, capture
other state and unwind with partial output. The compiler specializes
a private function parameter to a named target. It cannot export a
parameter for an arbitrary caller-defined operation. This leaves
`piece.rs` partial. Built-ins still call K through `num_piece`.

`num_segment` takes a template, a byte cursor and a destination for one
literal run. It shares `num_scan` with both descriptor entry points.
On success `pos` counts bytes written and `next` is the new cursor.
A true `hole` requests the next piece even when the hole ends the template.
At end of input `hole` is false. Each step validates the bytes it consumes.
Status 1 gives the required size in `pos` and leaves `next` at the input
cursor for retry. Status 2 rejects a bad cursor or ill-formed UTF-8.
Neither failure publishes bytes or consumes a callback.

## Reproduction

Supply executable paths in `LASER` and `LASER_LEAN_CHECK` and writable
directories in `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`. From this
directory, `./check.sh k` verifies and builds the standalone native64
and wasm32 library without a Rust tree. The K sources and base snapshot
007 are committed. The check compares the vendored bytes with the
newest published snapshot in a full checkout and checks the recorded
SHA-256 even in a standalone export. `oracle/join.sh` includes only the
scalar decoder and validator from the unchanged vendored text file.

For `./check.sh`, also export `RUST_TREE` pointing at the Exact3 root.
Supply `EXACT3_PIN` and `K_PIN` to identify the reference and compiler
revisions. Missing pin labels are recorded as null. The check hashes
the source inputs and the actual compiler independently. Use the pinned
Rust toolchain with the wasm32-unknown-unknown target, clang, llvm-ar,
wasm-ld, Python 3 and Node. Isolated workspaces retain the original
manifests and release settings. They generate lockfiles offline and run
locked. The color dependency libm 0.2.16 must be cached.

The check writes [evidence.json](evidence.json) here and all build outputs
under `$CARGO_TARGET_DIR/exact-num`. It runs fresh by default.
`NUM_RESUME=1 ./check.sh` can reuse successful three-arm batches only
when the compiler executable, K source and generated shard bytes match.
`./check.sh bench` runs one parse-and-append workload independently.

## Scaffolding outside coverage

The harness under `oracle/` excluding `adapter/` is 3,259 lines, including
the benchmark, runner helpers, mutations and K vector decoder. The Rust
adapter is 262 lines. The top-level check.sh adds 54 lines.

* `stock.sh`, `fixtures.py` and `harvest.rs` collect Rust answers. Generators,
  seeds and iterations stay in Rust and run serially for deterministic order.
* `batch.lsrk` and `batches.py` replay every binary record under
  `laser test`. Each little-endian record stores kind and mode as u32,
  two u64 payloads, a u32 byte length and its bytes. Heterogeneous cases
  become literal K vectors. The raw API refusal cases live in
  `oracle/refusals.lsrk`.
* `build.sh` checks both targets and replays the stream natively and via
  Node. `mutate.py` tests each change against the direct tests and literal
  vectors, then runs surviving mutants against the binary stream on Wasm.
* `integrate.sh` replaces the package implementation with the adapter.
  It links all three test modules and copies the inline JavaScript tests
  byte for byte. Only the two constant name tables come from K at build
  time. `sensitivity.py` checks two K mutations against the public APIs
  of the real color dependency.
* `generated.rs` compares two million number and CSS inputs and one
  million templates per entry against the Rust package. It also checks
  malformed UTF-8 against Rust validation and the K byte APIs. These
  extra comparisons run on native builds with normal and forced checks.
* `observe.py` instruments a test copy of the generated bindings after
  each native call. `calls.rs` compares the adapter with stock Rust and
  requires the intended K call for each probe. A second build substitutes
  stock Rust for the adapter and must trip every call check.
* `results.py` requires version 2 reports with one complete entry for
  the requested file and a pass for every test in its source. Reusable
  receipts require this validation plus a matching content digest.

The portable ABI is limited to u32 lengths and indices. A Fixed precision
or required byte count outside that range yields `fmt::Error` from the
adapter's Display implementation. Rust callers of infallible formatting
helpers can still panic on a formatting error. K can report a larger
u64 byte requirement without materializing the output. The comparison
uses release wrapping for civil dates and release behavior for mismatched
hole counts. Debug-only Rust assertions are outside the comparison.

## Mutation sweep

The second audit's exploratory run used compiler dc92ac9b and the ten
implementation files in the production join at 763df512. The update
on 3214567e repeats the sweep only for `records.lsrk` and `piece.lsrk`.
Its sample is in `oracle/plan-sweep.tsv`. The live gate retains the
original Piece regressions at the corresponding new source locations. Run this from the crate directory
with the same tool environment and a writable temporary directory.

```bash
for file in records utf8 js lib piece writer date text digits decimal; do
    kmutate "$file.lsrk" --root "$PWD" --run 'bash oracle/trial.sh' \
        --jobs 3 --timeout 45 --out "$TMPDIR/$file.tsv"
done
```

Each invocation first tests an unchanged copy. The command joins each
private copy and runs the K tests with the committed Rust answers in
`oracle/vectors.lsrk`. The normal check regenerates and compares this
file byte for byte. `oracle/kmutate.tsv` records the initial sample in
file order, omitting elapsed time, priority and the source line text.
The sweep uses the tool's default limit of 40 mutations per file.
A nonzero exit in that exploratory tool can include an invalid program.

The live gate replays every initial survivor and timeout apart from
the equivalent changes explained in `mutation-survivors.tsv`. It also
runs the hand-selected seeds. Each refusal must name a failing K test
or binary record. The record-only K module has no mutable expressions.
