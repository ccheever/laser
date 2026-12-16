# Surface group

## Ibex and terminal providers

At the compiler pin in surface/evidence.json, a one-line extern.lsrk

    extern fn vm_push(value: u64) -> u64

gives this diagnostic from laser check

    extern.lsrk: K line 1: expected fn or pub fn

wire.rs uses vm.push_root, vm.root_at, array_get, heap_string_to_rust
and property operations. surface_js.rs also requires external native
registration, live typed array loans, callback calls, exception stacks
and a shared SurfaceStore. There is no K Ibex VM or compatible live
terminal store in this checkout. We need live rooted handles across
collector calls and a frame owner that can outlive a call. Following
workaround 17, use synchronous K requests and return VM completions by
value. Leave actual VM and store operations in the host and report both
rows partial. No external Rust types are counted as ported.

## Dependent

The pinned package has no reverse Cargo dependency. The integrated gate
requires one. No synthetic consumer gets rung 3 credit.

## Friction

The joint driver hardcodes a six-module production order and provides
only types.lsrk at the first archive build. For an edit loan across
a foreign call use a numeric slice with a documented field order.
Prefer an imported ValueTraversal row array as a foreign edit loan.
See surface/NOTES.md for the request to the lead.

A single ID arena or Plan projection above the u32 slice bound still
needs chunking. This is a remaining adapter limitation. The largest
ordinary VM loan tested is much smaller. An example in wide.lsrk

    pub fn byte_at(raw: Slice[u8], i: u64) -> u8:
        return raw[i]

    check wide.lsrk: FAILED (0.31 ms, 1 diags, 0/1 checks deleted)
      [LSR0105] Error line 2:2 (47..60): storage index or extent: expected `u32`, found `u64`

The installation test initially used `if r>>48!=as_u64(effects[i])`.
The compiler reported `[LSR0010] mixing operator precedence classes
requires explicit parentheses (...)`. Wrote `if (r>>48)!=as_u64(effects[i])`.
A documented precedence rule for shift versus comparison would let
the direct spelling work.

Ibex register_named_external_native retains a static module key.
Passing a short loan built from K's property buffer produced
`error[E0597]: bytes does not live long enough` and
`argument requires that bytes is borrowed for 'static`. The bridge
uses the exact static name after asserting equality with K. A generated
Rust constant for exported K literals would eliminate that duplication.

## Joint provider refresh

The lead's image.lsrk and surface.lsrk copies differ from the current
terminal port. The lead also needs the TermKey sibling and table.lsrk.
The standalone archive uses the updated files. The parent replay and
joint archive passed with its existing dependency set. Its full vendor
gate remains outside the group's write scope.

## Residual Rust ownership

The public wire error spelling still uses Rust Debug on Plan values,
including exact-num rendering. Adding plan/values/format.lsrk requires
the numeric and escape helpers in the production and focused join.
The lead controls both lists. The adapter still owns scratch Vec sizes,
Plan table projection, JS-to-native tag conversion, VM failures, roots
and heap operations. The native method switch, frame extraction, bind,
unsubscribe and thread-local context lifetime remain host code. Root
indices and names are session-local. The checks do not establish parity
under allocation failure, GC at every effect or arbitrary reentrancy.
