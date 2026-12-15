# exact-num in Laser K

Experimental port of Exact3 fa6a2bcc. The Rust crate remains the reference.
Join these sources in dependency order for shared record types. All state is
per call. The caller owns input bytes, piece descriptors and destination storage.
K owns the working arrays, rounding, grammar, cursor and decision to publish.
No host callbacks, heap or retained references are needed.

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
| Piece, Piece::push_to | num_piece | K dispatches one tag and payload. |
| Piece for str, String, Rc<str>, shared references | tag 0, byte range in borrowed UTF-8 | Caller keeps storage alive. References use the same descriptor as the referent. Custom pieces may supply their rendered bytes. |
| Piece for char, bool | tags 1, 2 | K validates and encodes a scalar or boolean. |
| Piece for u8, u16, u32, u64, usize | tag 3 | Caller widens to u64. K writes digits. |
| Piece for i32, i64, isize | tag 4 | Caller sign extends to i64 and passes its bits. K writes sign and digits. |
| Piece for Shortest, Shortest32 | tags 5, 6 | K formats the payload bits. |
| fill, text! | num_fill | K fills a fresh prefix from template and arguments. |
| fill_into, push_text! | num_fill_into | K appends to an existing prefix. The same calls serve as the K equivalents of the macros. |

Lengths and indices fit u32. Input grammar accepts only ASCII, which
excludes invalid UTF-8. Templates and strings require UTF-8 validation.
Use round-to-nearest even with gradual underflow. Pass NaNs as integer
bits. Writers use an exclusive destination slice. Only consume a new
prefix on success. Discard unpublished output on an unexpected trap.

## Buffer contract

The signatures are in the K sources and the generated `scratch/num.h`.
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

## Reproduction

Run in Bash on the pinned lane host with its Rust toolchain, clang,
llvm-ar, wasm-ld, Python 3 and Node. The two Cargo workspaces created
under scratch isolate num and color from the unrelated ibex Git
dependency. Cargo uses the original manifests and release settings,
generates isolated locks offline and runs locked. The color dependency
libm 0.2.16 must be cached.

```bash
source /Users/ccheever/k-port/lanes/num/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/num"
./check.sh
./check.sh bench
cd "$LANE_ROOT/laser"
TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1 npm_config_cache="$LANE_ROOT/scratch/npm" npm_config_update_notifier=false npm --offline run check
```

The default check runs fresh and writes [evidence.json](evidence.json).
To continue an interrupted run only, `NUM_RESUME=1 ./check.sh` reuses
successful three-arm batches if the compiler executable, K source and
generated test input hash match. The optional benchmark runs one
parse-and-append workload independently.

## Scaffolding outside coverage

The harness under `oracle/` excluding adapter/ is 1,120 lines, including
the benchmark, runner helpers, mutations and K vector decoder.
The Rust adapter is 258 lines. The top-level check.sh adds 25 lines.
Generated bindings, temporary workspaces and vectors live under scratch.

* `stock.sh`, `fixtures.py` and `harvest.rs` collect Rust answers without
  linking K. The pin's generators, seeds and iterations stay in Rust.
  The script serializes the reference sweeps for deterministic order.
* `batch.lsrk` and `batches.py` replay every binary record under
  `laser test`. Each little-endian record stores kind and mode as u32,
  two u64 payloads, a u32 byte length and its bytes. Small heterogeneous
  cases become literal K vectors. The three previously ported test
  files retain complete status under the revised lane rules.
* `build.sh` checks both targets and replays the same stream natively
  and via Node. `mutate.py` runs each seeded source change separately.
* `integrate.sh` substitutes the Rust adapter in a disposable workspace.
  The three unmodified test modules are linked directly. The inline
  JavaScript tests are copied byte for byte. K supplies the two name
  tables at build time. The adapter owns Rust String allocation, tag
  marshalling and borrowing. It materializes external Piece values
  as UTF-8 before the call. The tests cover all crate-provided pieces.
  Side effects of arbitrary caller-defined Piece implementations
  that inspect the destination or depend on lazy evaluation are outside
  this adapter's evidence. Portable lengths are limited to u32.
