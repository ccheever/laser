# host/tui-stub

## Rung 3

The pin has no reverse Cargo dependency on exact-tui-stub. A test of its
own binaries cannot establish the dependent half of the integration gate.

## Friction

The ABI library path must immediately follow `--static-lib`. Passing
`--static-lib --emit-abi dir -o path` sent the next flag to ar and
produced `ar: error: unknown option -`. Using `--emit-abi dir --static-lib path`
works. A missing path diagnostic before running the archiver would help.

### Crate facade

The only operations in host/tui-stub/src/lib.rs are module declarations,
feature gates and public reexports such as pub use reload::ReloadStatus.
From a scratch directory with types.lsrk, laser check lib.lsrk on

```
pub from "types.lsrk" import TuiStatus
```

printed `lib.lsrk: K line 1: expected fn or pub fn`. With just
`from "types.lsrk" import TuiStatus` the diagnostic ends in
`lib.lsrk: K: expected a declaration or function`. A public import
in a declarations-only module would express the reexport. Use direct
sibling imports today. The Rust feature facade stays in place. The
worker and driver exports also need the other owners.

### VM and lifetime boundary

From host/tui-stub/src/reload.rs, vm.unpin_host_root(root) and
vm.call_value on a pinned closure need a live VM, GC handles and a
reentrant callback. The following entire file under laser check vm.lsrk

```
extern fn vm_unpin(token: u32) -> bool
```

printed `vm.lsrk: K line 1: expected fn or pub fn`. laser check args.lsrk on

```
pub record Callback:
    root: u32
    args: Slice[u64]
```

with one tab for each indent printed
`args.lsrk: K line 3: public record fields require a fixed-width integer`.
A VM provider with checked, generational root slots and synchronous
request completions is needed. No K Ibex VM or heap is present in the
checkout. K can detach indices and issue decisions. Rust still holds
the actual callback roots, invokes the VM and builds its heap objects.
Borrow arguments only until the next effect. Keep reload.rs partial.

### Nonterminating mutant

In reload/metrics.lsrk, `while lo<hi:` was changed to `while lo<=hi:`
by kmutate. Its optimized process stopped making progress. I stopped
that probe. The runner had no resulting metrics.tsv. The K now uses
`for turn in 0..<32:` with an early exit. A half-open u32 binary search
needs at most 32 comparisons. A per-arm runtime fuel budget for seeded
runs would keep the original spelling practical. The rerun refused 39
of 40. Equality was already returned before the surviving comparison.

## Work assigned to other writers

GROUPS.tsv leaves 16 files, 12,720 Rust lines, with the six ready
groups surface, serve, kernel, build, worker and driver. Each includes
the test file it owns, where applicable. These groups are outside the
lead writer's allocation. None of their bodies or test files is counted
in the lead coverage. In particular the two net tests in
serve_integration.rs bind TCP sockets and require the serve owner and a
network-permitted run. The default suite excludes them.

## Remaining integration

The adapted package still depends on Rust implementations of Ibex VM,
heap, value and platform APIs. There is no K owner in this checkout
that can pin, trace and retire Ibex heap objects across reentrant calls.
A request controller can order detachment, admission, timer disposition
and publication but cannot implement the GC, native binding, promise
machinery, exception handling and host channels. The adapter still owns
some dispatch decisions, allocation and resource tables. Source-level
replacement of the whole module needs that VM boundary and a worker
owner. No K stand-in for those effects is credited.
