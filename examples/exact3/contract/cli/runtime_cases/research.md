# Runtime replay observations

The first revision contains eight rows. Node IDs differ from row offsets.
A second-child lookup over these immutable views needs no heap. Rust still
produces the plan and full revision. K selects the list, resolves its
second child and publishes three raw float words on success.

The benchmark workload is this same list query over identical compact
columns. Compare seven alternating pairs of optimized Rust and K calls,
including the checked native boundary and excluding setup. Record raw
elapsed nanoseconds per batch. Neither query grows a container. Count
input words and output storage separately. This cannot measure the engine
or establish speed parity. Wasm build JSON omits native lsri_hash, so
the check reads the verification counts common to both reports.

## Producer joins

The pinned driver group had no implementation. The local text stage
query uses the lead's compile_call module. It reconstructs the small
successful prefix on each request and discards the private record. The
adapter supplies each requested callback, preserving Rust's original
vars warning discard. Rust still implements the callbacks for expansion,
analysis and lowering. This stage query does not replace them.

The group reuses projection, proof and location joins in scratch. Native
integration compiled the unmodified behavior and it tests with the K
syntax lexer, device step parser, function-cycle detector, JSON writer,
Lean emitter and selection map code. Both focused binaries passed in
the initial producer experiment. The full stock suite failed seven
targets including an aborted small-stack process. An early adapted
experiment exposed a cfg-gated steps audit observer to the source scan.
Use the parser bridge and converter only. Separate the oracle target
from integration to prevent Cargo reusing adapted artifacts in stock.
The first attempt to share a target produced E0463 for contract-lower.
