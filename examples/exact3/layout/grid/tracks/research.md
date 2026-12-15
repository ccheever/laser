# Grid track study

The first join reused the grid snapshot of layout/unit. The stock grid
fixtures produced 3,529 distinct arguments to unit. Compact byte batches
kept Pilot and both native builds on the same vectors. Replacing the
saturation with a narrowing cast failed replay. This only tests the
conversion. Rust still owns the solver that supplies its inputs.

Fraction arithmetic uses signed two-limb weights. The cast to binary32
rounds directly using the guard bit, discarded bits and significand parity.
A first equality mutant survived when the test carry was unchanged. The
trace also lacked expected calls because Cargo reused a test binary across
scratch overlays. Separate target directories and a nonintegral equality
case fixed both gaps. The three arms agreed on 3,927 vectors, including
signed weight subtraction and sums over 64 bits.

The length resolver is a local subset of layout/api style/resolve and
calculation. The grid snapshot lacks these functions. The authored
percentage file is copied unchanged from layout/api/lengths. A fixed
64-node stack evaluates prefix calculations, including binary32 terms
within comparisons. The frozen grid exchange schema and nested layout
styles still need a single join. Rust transport exposes private table
words and the comparison flag in the scratch copy. The first 87 replay
tests reached the native and interpreted arms with 35 mutations rejected.

## Timing plan

Measure fractional expansion with 64 mixed weights and frozen bases,
including carry across a row. Compare Rust and the K native call per
track on the same generated input. Keep all elapsed nanoseconds, check
every output before timing, alternate order and repeat Rust for noise.
Use median paired relative change as a descriptive baseline. Report
process peak RSS and live carry size. This includes the generated ABI
and excludes allocation of a full solver. No adoption threshold is tested.

## Planning and spread

K packs one generation stamp, an i64 value and one dirty index in each
plan cell. The dirty prefix is a LIFO stack independent of which cells
the indices name. This reserves all insertion storage before any update.
The spread scans, prepares and distributes one row per call, even when
the only observable work is a visit to a growth limit. The enclosing
axis owns the ordinary step budget. K returns the debug visit count.
Replay compares the cursor, phase, target class, remaining space, dirty
count and debug visits after each step, then the order and values of the
drain. A separate trace checks generation rollover and every old stamp.
The private test rejects missing capacity, checks the 4,096-track bound,
retries a refused scan and then drops its unfinished draft.

The plain native library and GdTrackSession use the same functions. In
the generated session interface the axis plan and individual spans have
distinct lifetimes. One session requests a track, advances and hands a
five-word proposal to the other. The Rust adapter maps variant payloads,
copies the calculation table into temporary words, applies the returned
debug charge and holds the two session handles. K owns all growable plan
and spread storage, generation logic and sizing decisions. An exhausted
native allocation was not injected. The replay uses an explicit capacity
to force the same refusal before publication. No thread transfer, release
profile solver integration or whole-grid replacement is claimed.
