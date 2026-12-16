# Media lane

## Integration evidence

At the pin the workspace has no Cargo edge to exact-android. Its
integration targets consume the library. They cannot establish a test
of a dependent package. Do not assign rung 3 without that evidence.

## Contiguous provider limit

No Rust body awaits a shared type or compiler feature. All four source
rows have K implementations. Their ownership status does not establish
unbounded input and output parity.

The generated ABI admits at most 4,294,967,295 elements in one loan.
Build [repro/slice.lsrk](repro/slice.lsrk) in scratch with
`$LASER build slice.lsrk --release --lean --static-lib libslice.a --emit-abi abi`.
Calling the emitted Rust wrapper on the two prefixes of a 2^32-byte
sparse mapping gave the following result on x86-64.

```text
max=Ok(4294967295) next=Err(OverflowTrap)
```

A u64 return still leaves the generated input conversion at
`u32::try_from(data.len())`. The tail readers work around this by
resuming in K. The wide symbol projection skips unused fields, but a
single effective icon larger than that bound still cannot enter the
schema and SVG providers. Their contiguous path, segments and result
need a resumable interface. This limits the input range of encode_symbol
(lines 16–78 of 95 in symbols.rs, 63 lines). The code is ported.
Using a huge effective path can still exhaust storage or fail the
adapter's checked conversion even where Rust accepts the string.

Publication also assumes a single indexed scene projection and a
single draft per tail, with the top two u32 result lengths reserved.
The affected writer bodies are video.rs lines 33–110 (78 of 165),
vectors.rs 124–220 (97 of 308) and transforms.rs 26–112 (87 of 201).
The needed capability there is segmented scene and output loans. The
large-input tests exercise readers, not multi-gigabyte publication.
These are limits of the current provider interfaces. No additional
unported lines are attributed to the compiler.

## Friction

The joined release coalesces imports, while the smaller mutation build
used a simple concatenation. After adding the actual request types,
this put a native import after declarations. The build reported
`K line 435: place native imports before all declarations`. The focused
builder now puts imports first. A minimal example is

```k
const A: u32=0
from "types.lsrk" import AhRequest
pub fn op(r: AhRequest) -> u32:
    return r.op+A
```

I would prefer a module build that can link the existing private scene
and schema helpers without joining files. The current import ordering
itself is clear. No compiler change was needed.

The omitted-feature Rust adapter initially imported VectorPaint and
projected vector events even with exact_vectors absent. The loan
builder now gates that import, event stream, table and traversal on
the same configuration as exact-scene. The scratch ABI still builds
all media exports so a transforms-only client can link the same
library. This was an adapter issue. The K types needed no change.

## Scope of the evidence

All nine rows are stopped at the dependent gate. The full crate suite
has twelve ignored cases in both runs. None is in the five assigned
test targets. Source queries test host code as text. Device and JVM
execution are outside the evidence recorded here. No pin changes,
new dependencies or fabrication of a consumer would resolve the
missing dependency at this revision.
