# 3D port constraints

## Integration scope

All 13 assignments remain fixed in GROUPS.tsv. The lead has implemented
values, sun, clusters, effects, geometry, visibility, models, animation,
sockets, maps, sky, atlas and the producer. The full native producer join passed. The unfiltered development
and explicitly ignored runs expose the two reference failures below.
The typed renderer callbacks run in the disposable workspace.
The release and development results are reported separately.

## Reproduce both failures

Source the lane environment and run these commands from the original
game workspace. The first runs both complete development packages.
The second selects the one ignored case separately. Both commands
exit 101 here.

```sh
source /Users/ccheever/k-port/lanes/game-3d-lead/lane-env.sh
cd "$LANE_ROOT/rust/game"
cargo test --jobs 1 --offline --locked --no-fail-fast \
  -p exact-game-3d -p exact-game-sky -- --test-threads=2
cargo test --offline --locked -p exact-game-3d --test suite -- \
  --ignored --exact animation_states::a_moved_paused_owner_and_its_palette_use_the_same_frame_phase \
  --test-threads=1
```

To compare the affected cases against K, set
`RUST_TREE="$LANE_ROOT/rust"` in the environment and run
`./check.sh` in `laser/examples/exact3/game/3d`. Its disposable
overlay retains the original assertions. Run `./check.sh development`
to regenerate the full [paired development comparison](oracle/development.json).

## Development suite

On compiler 3214567e the [unfiltered comparison](oracle/development.json)
matched all 399 outcomes on the stock tree and the K overlay.
Each passed 354 cases across eight programs, ignored 44 and failed
only registration. Both exited 101 with the same Bun diagnostic. The separately selected paused-owner failure is described
at the end of this file.

The stock Cargo invocation used the disposable game workspace and the
pinned Rust toolchain with `cargo test --offline --locked -p exact-game-3d
-p exact-game-mesh-gen`. Its suite stopped at
`every_test_file_is_registered`. The diagnostic in scratch/stock.log is

```text
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
test result: FAILED. 317 passed; 1 failed; 42 ignored; 0 measured; 0 filtered out; finished in 38.55s
```

The only Bun on PATH is 1.4.2. The pinned fallback executable is absent.
The lane forbids installs. Keep that test intact and rerun the development
profile with the pinned runtime when available. Release and development
are distinct results. No ignored tests were enabled.

The matching adapter development command was
`cargo test --offline --locked --no-fail-fast -p exact-game-3d -p exact-game-sky -- --test-threads=2`.
Its only failing case has the same Bun diagnostic, with 349 3D and five
sky passes, 44 ignores and no filters. The full scratch/dev4.log includes

```text
test every_test_file_is_registered ... FAILED
test result: FAILED. 317 passed; 1 failed; 42 ignored; 0 measured; 0 filtered out; finished in 83.05s
error: test failed, to rerun pass `-p exact-game-3d --test suite`
```

The values and sun overlay reproduced the same failure in
scratch/dev-sun.log. All 39 cases in the five sun files passed. The
unfiltered run had 354 passes, one failure and 44 ignores. It recorded
810 camera fits and all matched the independent Rust replay.

The complete native producer overlay on compiler 335a4d45 reproduced
the same registration failure with the full unfiltered development
command. It had 354 passes and 44 ignores across eight test programs.
The [run record](oracle/development.json) gives the archive digest,
pins, command and exit 101. This run had no extra numeric client
installed. The only test directly defined in tests/suite.rs is the
registration test. tests/suite/registered.rs only delegates that
check. No passing row is claimed for either file.

## Friction

### Freestanding Wasm copies, resolved in f9cf9aea46

At aa4e82d684f the fleet reported `wasm-ld: undefined symbol: memmove`
after 319 seconds. The small [request 59 example](../../feedback/repro/59-row-copy.lsrk)
returns the same 72-byte record twice. I want to keep
`return Twice(a: r, ok: true, b: r)` without requiring a C runtime.
The 3D wrapper selects Wasm bulk memory, so Clang can emit `memory.copy`.
Both that example and the full production unit failed on Clang 20.1.8
with `-mcpu=mvp` alone. Both linked when the wrapper supplied
`-mbulk-memory`. The earlier `-mno-bulk-memory` control still linked
on this host because Clang's bulk-memory optimization remained enabled.
I did not have the fleet's Clang 18.1.3 binary here.

To reproduce from this crate with a recent Clang, use the path printed
by the first line of the build log. The first direct link below is the
negative control. The second builds exactly the same K with the wrapper.

```sh
source /Users/ccheever/k-port/lanes/game-3d-lead/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/game/3d"
out=$(mktemp -d "$LANE_ROOT/scratch/wasm-copy.XXXXXX")
./check.sh build >"$out/build.log"
unit=$(head -1 "$out/build.log")/g3.lsrk
cat >"$out/mvp" <<'PYTHON'
#!/usr/bin/env python3
import os, sys
os.execvp("clang", ["clang", "-mcpu=mvp", *sys.argv[1:]])
PYTHON
chmod +x "$out/mvp"
LASER_WASM_CC="$out/mvp" "$LASER" build "$unit" --target=wasm32 --release --lean -o "$out/plain.wasm"
G3_WASM_CLANG="$out/mvp" LASER_WASM_CC="$PWD/oracle/wasm-cc.py" \
    "$LASER" build "$unit" --target=wasm32 --release --lean -o "$out/bulk.wasm"
```

The [build receipt](oracle/wasm-build.json) records the exact options,
module hashes and checks. The native and Wasm production units still
use all 91 original shared records.

### Writable record calls through update 5, resolved in update 6

The Rust signature `fn encode(m: &Material) -> [u8; PAYLOAD]` becomes
`g3_encode(m: G3Material, edit dst: Slice[u8]) -> bool`. The same happens
in the Override codec. A minimal `laser check app.lsrk` reproducer follows.


`types.lsrk`

```text
pub record Tint:
	red: u32
```

`write.lsrk`

```text
from "types.lsrk" import Tint
pub fn emit(v: Tint, edit dst: Slice[u8]) -> bool:
	if dst.len==0: return false
	dst[0]=as_u8(v.red)
	return true
```

`app.lsrk`

```text
from "types.lsrk" import Tint
from "write.lsrk" import emit
pub fn test_tint() -> bool:
	var dst: FixedArray[u8, 1]=fixed_new()
	return emit(v: Tint(red: 1), edit dst: dst.as_mut_slice())
```

Compiler output from scratch/readonly/errors.log follows.

```text
check app.lsrk (3 modules): FAILED (1.86 ms, 3 diags, 1/1 checks deleted)
app.lsrk:   [LSR0102] Error line 5:2 (129..187): unknown K function `emit`
    hint: Declare the function or import it from its defining module.
app.lsrk:   [LSR0203] Error line 2:1 (30..59): public symbol write.emit cannot be imported into K because shared records require a contract-free function with read-only inputs, plain integer records and no projections
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
app.lsrk:   [LSR0202] Error line 1:1 (0..29): unused import `Tint` from module `types` (Go/Roc hygiene rule)
    hint: Remove `Tint` from the import of types.lsrk.
```

The cross-file check in oracle/modules.py passes a record by value from
the material constructor to a finish and then to validation. The writable
callers and their definitions share one generated translation unit for
the library and differential. I want the same imported emit call above,
including the written bytes, on native and Wasm. No Rust fallback is used.

On 335a4d45 this exact three-file check reported zero diagnostics.
The 91 public rows all passed a further edit test, including all 502
field readbacks and writes to an independent output slice under a
length precondition. Both actual encoders now cross module boundaries
in the graph. The original diagnostic above is retained for comparison.

### Float records and lossless word transport

`Material::new([f32; 3])` and `Sun::new(Vec3, f32)` use f32 fields.
The shared schema uses `base_r: u32` and
`let x=f32_from_bits(dx)` when arithmetic is required. Integer transport
also preserves NaN payloads. The game math vector and dot product are
staged together. Importing shared `x: f32` fields without changing their
bit representation would simplify that last join.

The minimal consumer and provider for `laser check fit.lsrk` follow.

```text
// vector.lsrk
pub record Direction:
	x: f32

// fit.lsrk
from "vector.lsrk" import Direction
pub fn test_sun_direction() -> bool:
	let v=Direction(x: 1.0)
	return v.x>0.0
```

The diagnostic before update 4 with the scratch path elided was
`fit.lsrk: K line 1: vector.lsrk: K line 2: public record fields require a fixed-width integer`.
On 9d7587d8 this two-module check passed with no diagnostics and its
test passed on all three arms. Public float fields no longer force the
join. The vendor quaternion and vector records are private, so the library
still stages them with the provider. The preceding writable-output
example still reports LSR0203, LSR0102 and LSR0202 on 9d7587d8.

### Private provider names on 335a4d45 and 3214567e

Rust can use a crate-private vector or helper from another module.
The K math provider keeps GMV3 private, and the data provider keeps
helpers private. The real 3D records are public and do not have this
constraint. These three small files separate visibility from field type.

`provider.lsrk`

```text
record Vector:
	x: f32

fn square(x: f32) -> f32:
	return x*x

pub fn unit() -> bool:
	let v=Vector(x: 1.0)
	return square(v.x)==1.0
```

`vector.lsrk`

```text
from "provider.lsrk" import Vector
pub fn test_vector() -> bool:
	return Vector(x: 1.0).x==1.0
```

`helper.lsrk`

```text
from "provider.lsrk" import square
pub fn test_helper() -> bool:
	return square(1.0)==1.0
```

`laser check provider.lsrk` passed. The checks for vector.lsrk and
helper.lsrk each exited 1. These are the diagnostics from the two
independent consumers.

```text
vector.lsrk:   [LSR0102] Error line 3:2 (66..94): unknown K function `Vector`
vector.lsrk:   [LSR0203] Error line 1:1 (0..34): module `provider` does not export public symbol `Vector`
helper.lsrk:   [LSR0102] Error line 3:2 (66..89): unknown K function `square`
helper.lsrk:   [LSR0203] Error line 1:1 (0..34): module `provider` does not export public symbol `square`
```

An explicit internal export shared between selected provider files
would let the build preserve these boundaries. The build instead
keeps the original private declarations beside the functions that
use them. The unchanged vendor sources remain verifiable by digest.
All 91 public 3D records are independently importable.

### Native linking on macOS

The first `laser test schema.lsrk --json` failed at the native link. Its
K is an ordinary record initializer such as
`let r=G3Span(first: 1, count: 2)` and field reads. Even an unchanged
schema test needs a compatible SDK. The key lines in scratch/schema.log
are

```text
Arm 1 (-O3) link error: clang multi-module link failed (exit status: 1):
ld64.lld: warning: directory not found for option -L/usr/local/lib
ld64.lld: error: could not load TAPI file at /Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd: malformed file
/Applications/Xcode.app/Contents/Developer/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk/usr/lib/libm.tbd:4:20: error: unknown target
                   arm64e.x1-macos, arm64e.x1-maccatalyst ]
                   ^~~~~~~~~~~~~~~
```

SDK 26 supplied with the command-line tools works for all three arms.
The package receipt includes both a versioned directory and a symlink.
An initial probe selected both paths and repeated the link failure.
The driver selects the SDK 26 symlink only when SDKROOT is unset. The
desired compiler behavior is to find a compatible SDK automatically.

### Full-width text cursor and mutation replay

The original Rust loop uses `at = end + 1`. K has a u32 index, so a
final unterminated line ending at u32 maximum must stop before that
addition. We use `if end==size: return end` and a checked increment for
the other case. A mutant that returned end unconditionally failed to
advance. Its first Wasm replay had to be stopped. The check now tests
both cursor boundaries before traversing the text, with a timeout on the
Node process. A standard checked line iterator over a byte loan would
make the terminal index unambiguous.

### Retained rows and nested replay lengths

The first retained-index build reported `g3.function 156 failed Lean
cutpoint check` for g3_lamp_sync. The smallest form is a slice-indexed
range end such as `for i in 0..<key[6]:`. Binding the end to
`let length=key[6]` and iterating to length passes, as described by
workaround 11. The test-side cursor also needed a separate function
to skip each variable-sized row list. The compiler reported
`suite.test_g3_lamp_index ... Lean cutpoint check failed` even with
local loop bounds. g3_lamp_trace_end keeps the same checked progression.
A direct loop over the borrowed length would keep that logic together.
This is resolved in K and does not require a Rust fallback.

### Byte constants in generated test filenames

The combined fault experiment used a temporary unit called
`faults-0.lsrk`. Its byte constants generated C identifiers such as
`laser_rom_faults-0_gd_repair`. Clang reported
`<stdin>:2487:38: error: expected ';' after top level declarator`
and stopped after twenty errors. This is the documented item 33. A
small example for the same filename is below.

```k
const ROW: Slice[u8]=b"frame"

@export_abi
pub fn test_row() -> bool:
	return ROW[0]==102
```

An underscore in the generated basename avoids this issue. The desired
compiler behaviour is to escape punctuation in generated C names.

### Independent glow test loops

The Wasm gate reported `suite.test_g3_glow_boundaries (function 93),
declared on K line 1579: Lean cutpoint check failed. Function not proved.
See loops on K lines 1590, 1601, 1603, 1606.` The small form is the
short-loan checks, six admission lanes and 17 independent sample rows
in effects/oracle/glow.lsrk in one test with shared arrays. Separate
tests prove with the same data. A diagnostic identifying the failed
loop obligation would help keep the original shared setup.

### Geometry replay loops

The Wasm test reported `suite.test_g3_heights ... Lean cutpoint check
failed` for the mesh loop plus the sample and digest loops. Extracting
just the mesh body left the same failure in g3_test_height_row. The
reproducer is a variable-length loop making completion calls on a
writable sample slice followed by two independent digest loops in the
same function, as in geometry/oracle/height.lsrk before splitting.
Using a helper for sampling and another for both digest loops preserves
the comparisons. A local diagnostic naming the proof obligation would
make it easier to keep the three passes next to one another.

### A lathe with two inner passes

Lean reported `suite.g3_shape_lathe ... Lean cutpoint check failed.
Function not proved. See loops on K lines 2442, 2450, 2455.` A
profile loop that writes a ring of vertices and then its triangle
indices into separate loans reproduced this. Moving the two inner
loops into g3_profile_band and returning both counts made the same
operations verify. The original loop would be simpler to write if
the gate could handle two sequential nested loops with separate
cursors or name the invariant it needs.

The ribbon replay also reported `suite.g3_test_ribbon_row ... Lean
cutpoint check failed. Function not proved. See loops on K lines 3606,
3623.` Moving only the scratch initialization into g3_test_poison
left the same diagnostic at the input copy loop on line 3612. The
reproducer is a dynamic trip count copying coordinates to a fixed
array, a series of short-loan calls and a second loop dirtying the
frame scratch. Using g3_test_path for the first loop as well allowed
both passes to verify. The requested form keeps those two loops in
the one test beside the status checks.

### Ordered transfer replay

Lean reported `suite.g3_test_model_transfer ... Lean cutpoint check
failed ... loops on K lines 3237, 3245, 3283`. Splitting out the batch
and rectangle check left the same diagnostic on the outer loop at
3290. The small triggering form is a variable trip count with a
carried cursor and mask across a helper that borrows four arrays for
exclusive edits. The replay now checks the number of steps against
128, iterates to that constant and stops at the observed count. It
refuses larger inputs. The longest reference has 79 steps. The shipping
step protocol has no such limit. A dynamic count with those same
short-lived loans would be preferable.

## Paused owner on the pinned tree

The explicitly ignored development test
`animation_states::a_moved_paused_owner_and_its_palette_use_the_same_frame_phase`
fails on the pinned Rust tree as well as the clock overlay. Both print
`3d/tests/animation_states.rs:299:9: assertion failed: !r.wants_frame(&sim, &v)`.
The isolated stock run exited 101 with zero passed and one failed.
This happens before the test compares device pixels. The original test
remains unedited. The joined animation check runs it separately in both
trees and requires that same location and assertion, while counting it
as a known failure. Any other failure or a change in stock behavior
requires rechecking the comparison. The animation_states.rs ledger
cannot claim every input while the second draw is unreachable.
