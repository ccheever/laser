# Media lane

## Integration evidence

At the pin the workspace has no Cargo edge to exact-android. Its
integration targets consume the library. They cannot establish a test
of a dependent package. Do not assign rung 3 without that evidence.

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
