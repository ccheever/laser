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

## Admission and documents

[observed] At compiler dc92ac9b the same ordered join retains access to
private grant helpers. Shared record imports alone do not remove that
dependency. The 232 cases include 94 new comparisons for namespace
selection, operation admission, normalized paths, guest errors and
lease constructors. All 18 mutants failed. Context presence and validated
grant rows are input facts. The host still needs to perform the requested
I/O. The serialization cost of an entire borrowed grant set is unmeasured.
The path stack and guest text require output loans. The generic Rust
admit function also takes non-filesystem operations outside this subset.

## Digest and lock state

[observed] SHA-256 uses vendored exact-grants. SHA-384/512 use the
unchanged data/crypto/sha512.lsrk compression function, with local
streaming, wide length padding and hex in fs_more.lsrk. The build
normalizes indentation in scratch. The 277 tests include 37 digest
comparisons using two input pieces, 7 actual chmod outcomes and a
two-session contention and release trace. All 24 mutations failed.
Lock storage uses two header words plus one per descriptor and linear
lookup. This has different scaling from the stock HashMap.

## Completion traces

[observed] The 302 three-arm and Wasm tests cover 301 Rust vectors and
one private state test. The additional observations are physical target
and leftover state, success or refusal, elapsed cancellation polls and
read length. Internal sync ordering and post-rename sync failure use
synthetic completions. No OS fault injector ran. The first runner stopped
with "AssertionError: private" because it selected a private test as an
oracle vector. Repaired selection retains the private test and includes
the atomic vectors. All 31 mutations are now refused.

## Linux adapter

[observed] The adapter extracts 96 lines of declarations, rejecting any
function. It links generated K bindings, libc, getrandom, exact-grants
value types and tempfile. The original seeded.rs compiles against this
library as exact_fs. Six runtime cases pass. The seventh opens text
under the pinned CARGO_MANIFEST_DIR and checks literal Rust statements.
That assertion is unchanged and supplies no K evidence. The separate
private Windows path tests run unchanged against a K bridge on Linux.
The adapter regenerates the same 301 vectors byte for byte, including
the private Windows path module through its own bridge. Rung 3 remains
unavailable with no consumer at the pin. The bridge still has host
policy and allocation (see coverage), so these results do not establish
replacement. Compiler dc92ac9b approved 610 sites and left 241 checked.

## General grant operations

[observed] The adapter now passes a row per grant into K (finite
native-module lists expand into one row per operation). Vendored the
remaining exact-grants dependencies for gr_permits. Rust's GrantSet
is still the input API. The caller marshals family and scheme IDs.
The joined test had 319 vectors plus private cleanup. All four builds
passed after linking the installed wasm32 compiler builtins for
__multi3, with no fs Rust in Wasm. The full failing linker message
is in the lane BLOCKERS.md. An early mutation selection printed
"redefinition of 'laser_test_efs_private_cleanup'". The harness now
excludes test functions from its helper closure. Compiler errors do
not count as refused mutations.

## Observing seeded operations

[observed] Compiled the pinned seeded.rs again against a recording
facade over the reference. Its serial run emits 27 actual calls, including
the loop over four escape attempts. Each captures the operation, source,
destination, flags, permission answers, envelope, input, result category
and byte, text or mode payload in oracle/seeded.txt. K replays admission
and initial requests. This does not model effects on a real disk in
Pilot. The Linux adapter run checks the physical fixtures. The remaining
static Rust source case still exercises no filesystem API. After extending
the private helper file a mutation compile failed with "redefinition of
'laser_efs_seeded_case'". Selecting exactly the private test body fixed
the runner. 347 checks passed with 39 mutations rejected.

## Unix traversal and publication

[observed] The 368 checks include 340 comparisons with the reference,
27 observed calls and one private cleanup test. All 45 seeded mutations
failed. 36 additional Linux observations agree across two executions of
the same Rust script. K selects the native grant and path components,
checks link ownership, decides recursive removal progress by batches,
splits the publication source, orders syncs and retains guard refusals.
The host owns the File loans, call stack, dynamic byte and identity
buffers, metadata queries and resolver closure. Neither link races nor
all host fault sequences have differential evidence. The unsupported
platform branch of app_fs.rs does not compile into the Unix oracle.

## Direct paths and document actions

[observed] All 19 unconfined perform variants now have K requests and
a separate real-disk differential script. K formats lock handles and
unlock errors, rejects unsupported document operations before filesystem
effects, checks location identity and renders DocumentError. The direct
suite passed 409 tests, 51 mutation refusals, 55 paired Linux observations
and the unchanged Rust tests. The first handle build reported
"K line 1408: invalid assignment target" for rest /= 10. Assigning the
quotient explicitly works. The handle parser and decimal conversion are
local until a numbered base snapshot includes number.lsrk.

## Private entry points

[observed] The grant parser at grants/src/lib.rs accepts app, doc,
home and bundle virtual roots. A desktop or music grant cannot be
constructed through the same parser. The reference executable imports
the pinned lib.rs as a module to call create_below directly, leaving
all functions unchanged. Nine paired cases cover mkdir, exclusive writes,
copy, non-regular input and atomic no-replace. Both binaries check for
temp leakage. The adapter executable has no module from the reference.
The 18 other private comparisons execute the exact text of the inactive
app_fs.rs implementation module in scratch. They check the common
fallback error and that callbacks do not run. This says nothing about
the Rust cfg selection or NT. The first 436-check pass rejected 54
changes. It compared lengths and existence for the private create paths.
