# Canvas dash cutter

Experimental port of exact-canvas-painter-dash at Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The only public Rust
item is DASHES. These are its operations and the private interfaces
used by the crate's tests.

| Rust | Laser K | Ownership and publication |
|---|---|---|
| DASHES, Cutter, Unit::accept | DashUnit, dash_accept | K consumes caller-paid doubles, stores clamped intervals and sums in f32 order. Return unpaired, inactive or an immutable accepted pattern. |
| Dash::new, active | dash_accept, dash_active | Pattern owns the interval arena and period until release. |
| Pattern::cut, Dash::centreline | dash_cut | Caller lends Stroke and point credit. K owns measurement, temporary runs and dots. Publish credit on both ordinary refusal and success, geometry only on success. |
| Stroke path, shift, rectangle, caps, matrix, offset | cp_cut request, DashFrame and scalar flags | Host retains the authored path. K reads each verb on a paid step. |
| Refusal::Exhausted, Transitions, Unpaired | status words | K decides the reason. A trap discards unpublished state with unknown charge. |
| Meter, CUT_LIMIT, Held, Cursor | DashMeter, DASH_LIMIT, K arenas and dash_next | One stroke owns work, visits and transition balance, one forward cursor per walk. Each arrival costs one step. |
| Measured::contours, push, corner, length | dash_measure, dash_push_as, dash_corner, DashMeasured | K holds ranges in stroke-local piece and chord arenas. Charge before storage. |
| Piece::at, between, Chord::parameter | dash_at, dash_between, dash_parameter | Pure K values. |
| Walk::locate, piece, segment, tidy | DashWalk, dash_locate, dash_piece, dash_segment, dash_tidy | Walk holds forward positions. The frame carries shift. The cutter owns segment scratch. |
| Dash::phase, corner, cuts, contour, Cuts::keep | dash_phase, dash_seam, dash_cuts, dash_contour, dash_keep | Reset phase each subpath. Share the transition budget through the last rectangle corner. |
| Centreline runs and dots | DashUnit.size, DashUnit.read, dash_publish | K selects, joins, orders and tidies. The painter takes the published copy via cp_dashed for outline expansion. |

## Run

Source the lane environment and run these commands from this directory.
For an independent checkout supply the pinned compiler in `LASER`, the
Lean checker in `LASER_LEAN_CHECK`, the pinned tree in `RUST_TREE` and
writable `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` paths. Scratch builds go
beside the Cargo target. Cargo uses the locked offline registry including
libm 0.2.16. Set `RUSTUP_TOOLCHAIN=1.100.1`. The checker uses the supplied
`K_PIN` or `LASER_PIN` and hashes the executable. Without either pin it
asks Git for the commit in the directory of the resolved executable.
Set `LASER_SOURCE` to its build checkout if the binary is elsewhere.
For an exported Rust tree supply `EXACT3_PIN`. A Git checkout can provide
its own commit. The drivers use Python 3.9+, Clang with sanitizers, ar
and Node.

```sh
export RUST_TREE="$LANE_ROOT/rust"
./check.sh
./check.sh bench
```

The first command after setup regenerates and checks the Rust vectors,
verifies the K, exercises the native owner and runs the original Rust tests
and the painter's tests through the adapter. It prints the path to its
scratch evidence.json. The [committed evidence](evidence.json) is a
snapshot. Running the check leaves all tracked files unchanged.
The success flag covers the native gate and the portable status query.
The full wasm32 build has a separate recorded failure in `wasm_cut`.
The oracle compares floating results by bits including signed zeros.
Two NaNs agree by class. See [research.md](research.md) for Pilot
coverage and compiler limits, and [the audit response](AUDIT-RESPONSE.md)
for the mutation witnesses and size boundaries.

To build the owner without any Rust source, unset `RUST_TREE` and run
`./check.sh k-only`. The result is a native static library and its ABI.
For a focused check against the committed vectors run `./check.sh probe`.
Reproduce the independent fault search from this directory with the
environment already set up. Each command tests the temporary copy.

```sh
for file in *.lsrk; do
    kmutate "$file" --root . --run './check.sh probe' --timeout 90 --out "$TMPDIR/$file.tsv"
done
```

A nonzero mutation search exit can indicate a surviving change. See
[the equivalence arguments](mutation-survivors.tsv) and the raw counts
in [research.md](research.md).

The optional benchmark alternates Rust and K over nine pairs of 128 cuts
of a 16,384-unit line. It prints elapsed nanoseconds, peak process KiB and
a hash of credit and geometry. Each pair also has two consecutive Rust timings as a noise control. See [raw samples](oracle/bench.txt).

## Calling the owner

Use one generated session slot per accepted pattern. The caller selects
the slot from the painter handle and releases it after the last reference.
The test adapter uses an Arc and serializes access with a Mutex. Its
generated session has exclusive ownership of the native allocation.

1. Pass f64 bit patterns in order. Call `feed` for each nonfinal loan
   and `accept` once with the last one. Status 0 means unpaired,
   1 means solid, 2 means active and 3 means storage failure or misuse.
   Keep the slot only for an active pattern. The portable `dash_status`
   computes the same classification without retaining any intervals.
2. Lend `cut` the painter's `cp_cut` request and four trace words.
   The header contains the handle, credit, shift, rectangle and cap flags,
   offset, matrix and verb count. Each verb has a tag and three packed
   points. The caller supplies well-formed painter values. K checks the
   extent and reads the count even if the request is a tail of a larger loan.
   The trace reports remaining credit, steps, chord visits and transitions.
   Cut status 0 means success, 1 means the transition limit, 2 means
   exhaustion and 3 means a malformed loan or call order. Status 5
   means success with a reply that requires multiple loans.
3. On success lend `read` exactly `size()` u64 words. The `cp_dashed` reply
   starts with zero and remaining credit. Each entry has a count, a flag
   (0 for a run or 2 for a dot) and packed f32 pairs. A short read writes
   nothing. The caller may retry. A successful read, another cut or release
   discards the pending result. The output arena can retain capacity until
   release. On ordinary refusal pass the status to the painter. Drop a
   trapped session and treat the charge as unknown.

The generated Rust session limits each individual loan to 2,147,483,647
words. A 14-word header leaves room for 536,870,908 verbs. The public
adapter batches patterns and large paths in groups of 4,096. It drains
the iterator without consulting its size hint. K carries the rounded
period, soundness and parity across batches. For a large path, call
`stage` on whole-verb requests and then `cut` with a header containing
the total count. A failed stage or completed cut clears the staged path.
K checks the extent before narrowing. An unknown verb is rejected on
its paid arrival. A short header precedes any charge.

A payload of 2,147,483,645 words still fits a single read. Above that
boundary, use `read_part` with successive word offsets from zero through
the header and payload. The last range closes the publication. `size`
counts both header words in u64. The adapter also uses this route for
ordinary replies longer than 4,096 words. This tests the same code on
practical workloads. The transfer size does not cap the stroke.
Each K arena still has a u32 item count. An unrepresentable count or
storage failure can refuse a pattern as Unpaired or a stroke as Exhausted.
We did not allocate multi-gigabyte inputs. The recording budget is
4,194,304 points. The private fixture and inspection helpers still use
single loans.

The Rust adapter encodes the borrowed path before a cut. Logical work and credit belong to K. The Rust painter owns
recording, outline expansion and rasterization in integrated tests. The
private test interface copies measurements and cursor snapshots. On an
empty piece lookup it translates the K refusal back to the original
Rust panic. On an empty chord lookup it returns None. No Rust
body performs measurement, flattening, interval walking or cutting for K.

## Size

Physical lines by `wc -l`, excluding vendored sources, generated bindings,
vectors and logs. Only the eight production K files count toward the port.

| Files | Lines |
|---|---:|
| Production K | 813 |
| Adapter Rust under oracle/adapter | 627 |
| Adapter K for private tests | 171 |
| Oracle and benchmark Rust | 1017 |
| Oracle K | 531 |
| Python drivers | 609 |
| C replay and JavaScript wasm runner | 40 + 16 |
| check.sh | 8 |
