# exact-fs port notes

## Operation selection

[observed] The reference suite has six Unix functional tests and one
source contract. The first differential extracts every FsOp occurrence
from seeded.rs and adds the declared set and seeded samples. All 72 agree
on both permission bits and destination arity across three arms and
Wasm32. Both mutant predicates failed. Lean had no runtime sites here.

[inferred] Time 50,000 full passes over the 19 operations in declaration
order, returning the same checksum on each side. Alternate order after
one warmup and keep all nine pairs. The Rust method can inline and the
K binding crosses an ABI. Both kernels use scalar state and no heap.
VmHWM measures the shared Linux process, so cannot attribute RSS to either.
No integrated timing, statistical parity or replacement claim.

```
required 950000 operations per sample, Rust_ns K_ns RSS_KiB
456404 1566069 2228
452729 1580551 2228
457557 1618377 2228
452820 1741823 2228
460410 1559769 2228
459890 1587141 2228
459369 1564066 2228
456445 2042183 2228
464146 2033721 2228
```

## Windows path semantics

[observed] Vendored the used exact-grants files unchanged (text, paths
and sha256). Base snapshot 001 lacks the corresponding path policy and
streaming hash. Standalone name validation allows DEL and C1 while drive
parsing refuses them. K uses the borrowed spelling as its component
stack. The oracle imports the pinned private windows_path.rs by path on
Linux. Initial drive mutation survived with "passed":134,"failed":0.
Adding /unix and app:/data/f exposed it. Eight mutations now fail.
Reopen is a request with the callback result forwarded by the host.
Windows syscalls are untested. The initial Rust harness failed E0514
(toolchain mismatch), then E0463 (missing transitive proc macros).
Run rustc from Exact3 with Cargo's rlibs and shared objects in scope.
