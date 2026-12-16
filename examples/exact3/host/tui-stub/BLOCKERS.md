# host/tui-stub

## Rung 3

The pin has no reverse Cargo dependency on exact-tui-stub. A test of its
own binaries cannot establish the dependent half of the integration gate.

## Friction

The ABI library path must immediately follow `--static-lib`. Passing
`--static-lib --emit-abi dir -o path` sent the next flag to ar and
produced `ar: error: unknown option -`. Using `--emit-abi dir --static-lib path`
works. A missing path diagnostic before running the archiver would help.

### Published modules without a live caller

The fleet build must compile every published module without adding a
test caller. With rows.lsrk containing

```
pub record Frame:
	root: u32
```

and unused.lsrk containing

```
from "rows.lsrk" import Frame
pub fn count(x: u32) -> u32:
	return x
```

`laser check unused.lsrk` reports `[LSR0202] Error line 1:1 (0..29):
unused import Frame from module rows`. Importing nested rows can also
require their underlying types at the call site (LSR0203). An explicit
module inclusion facility for a library would allow the compiler to
check all declarations in their original sibling files.

Inlining an unused provider verbatim exposes its public helpers at the
Wasm boundary. To reproduce, put the following in joined.lsrk and run
`laser build joined.lsrk --release --lean --target=wasm32 -o bad.wasm`.

```
pub record Frame:
	root: u32

pub fn add(edit rows: Arena[Frame], item: Frame) -> bool:
	facets fuel
	return rows.push(item)

pub fn count(x: u32) -> u32:
	return x
```

This reports `error: joined.add: Wasm Arena, Pool and Handle values
must stay inside a call. Export a function that operates on caller
slices.` Changing only `pub fn add` to `fn add` builds. The fleet
command applies that visibility change in scratch only to the inlined
shared helpers. The sibling files, record layouts, live imports and
exported application operations are unchanged.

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
sibling imports today. Update 7 resolves the facade by selecting a
constant manifest in K. The renderer emits Rust declarations. An
independent rustc projection checks all eight feature combinations.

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
Borrow arguments only until the next effect. The update 7 port now
uses explicit K continuations for all reload operations. The adapter
performs GC and VM calls and supplies opaque handle storage. The
session does not borrow a Rust context across a user callback.

### Nonterminating mutant

In reload/metrics.lsrk, `while lo<hi:` was changed to `while lo<=hi:`
by kmutate. Its optimized process stopped making progress. I stopped
that probe. The runner had no resulting metrics.tsv. The K now uses
`for turn in 0..<32:` with an early exit. A half-open u32 binary search
needs at most 32 comparisons. A per-arm runtime fuel budget for seeded
runs would keep the original spelling practical. The rerun refused 39
of 40. Equality was already returned before the surviving comparison.

### Private functions in published helper modules

The Rust overlay and diagnostics in reload.rs use helpers corresponding
to private gr_number, gr_put and kh_debug in the dependency ports.
Two scratch files reproduce the inability to import these helpers.

`hidden.lsrk`

```
fn tui_private(x: u32) -> u32:
	return x
```

`consume.lsrk`

```
from "hidden.lsrk" import tui_private
pub fn tui_read(x: u32) -> u32:
	return tui_private(x)
```

`laser check consume.lsrk` reports

    consume.lsrk:   [LSR0102] Error line 3:2 (71..92): unknown K function `tui_private`
    consume.lsrk:   [LSR0203] Error line 1:1 (0..37): module `hidden` does not export public symbol `tui_private`

The portable API would benefit from public helper exports in the
provider. The consumer currently joins unchanged private helper files.

### One Rust binding for a multi-module archive

The Rust integration uses one ffi module for all TUI operations.
Two files reproduce the difference between archive and binding exports.

`export.lsrk`

```
@export_abi
pub fn tui_exported(x: u32) -> u32:
	return x
```

`app.lsrk`

```
from "export.lsrk" import tui_exported
@export_abi
pub fn tui_read(x: u32) -> u32:
	return tui_exported(x)
```

`laser build app.lsrk --release --lean --emit-abi . --static-lib app.a`
succeeds. The archive defines both laser_tui_exported and laser_tui_read.
`grep 'pub fn tui_' app.rs` prints only

    pub fn tui_read(x: u32) -> Result<u32, LaserError> {

Separate module bindings are possible. A combined binding would let the
existing single-module adapter call all exports. The driver joins the
implementation bodies for that binding. It imports the shared records
without joining their definitions. All 20 passed on all four targets.

### Mutable slice parameters

In the surface listener trace corresponding to surface_js.rs, grouping
parameters after one edit leaves the second loan read-only. Running
laser check mut-slice.lsrk on

```
fn surface_edit(edit a,b: Slice[u64]) -> u64:
	a[0]=1
	let dst=b.take_mut(1)
	return dst[0]
```

printed the following error.

    [LSR1003] Error line 3:2 (55..76): cannot `.take_mut(...)` on read-only `Slice`

The trace now spells `edit a: Slice[u64], edit b: Slice[u64]` to mark
both loans. A diagnostic pointing to the second parameter and showing
where to repeat edit would have helped.

### Wasm cutpoint for the argument replay

In the wire.rs argument oracle, I wanted the decode, the loop comparing
its published columns and the short-output retries together. The
three-arm replay passed. The Lean build failed in that loop. A reduced
scratch file with the same diagnostic is shown here. The argument
decoder itself has been reduced to a return and the column reads removed.

```
fn tui_args(raw: Slice[u8], arity: u32, edit progress: Slice[u64], edit header: Slice[u64], edit data: Slice[u64], edit text: Slice[u8]) -> u32:
	return arity
@export_abi
pub fn tui_args_case(raw: Slice[u8],arity,code: u32,pos,x,y,n: u64,nodes,text: Slice[u8]) -> bool:
	var progress: FixedArray[u64, 4]=fixed_new()
	var heads: FixedArray[u64, 65]=fixed_new()
	var data: FixedArray[u64, 65]=fixed_new()
	var dst: FixedArray[u8, 64]=fixed_new()
	let status=tui_args(raw:,arity:,edit progress: progress.as_mut_slice(),edit header: heads.as_mut_slice(),edit data: data.as_mut_slice(),edit text: dst.as_mut_slice())
	let count=as_u32(x)
	for i in 0..<count:
		if tui_args(raw:,arity:,edit progress: progress.as_mut_slice(),edit header: heads.as_mut_slice().take_mut(count-1),edit data: data.as_mut_slice(),edit text: dst.as_mut_slice())!=0xfffffffd: return false
		if tui_args(raw:,arity:,edit progress: progress.as_mut_slice(),edit header: heads.as_mut_slice(),edit data: data.as_mut_slice().take_mut(count-1),edit text: dst.as_mut_slice())!=0xfffffffd: return false
		if tui_args(raw:,arity:,edit progress: progress.as_mut_slice(),edit header: heads.as_mut_slice(),edit data: data.as_mut_slice(),edit text: dst.as_mut_slice().take_mut(text.len-1))!=0xfffffffd: return false
	return tui_args(raw:,arity:,edit progress: progress.as_mut_slice(),edit header: heads.as_mut_slice().take_mut(count),edit data: data.as_mut_slice().take_mut(count),edit text: dst.as_mut_slice().take_mut(text.len))==0
```

Running `laser build cut7.lsrk --release --lean --target=wasm32 -o cut7.wasm` printed

    error: wasm32 Lean certify gate failed (0/14 sites Lean-certified)
    cut7.tui_args_case (function 1), declared on K line 4: Lean cutpoint check failed. Function not proved. See the loop on K line 11.

The test now passes the count to a separate column comparison function.
No change to the decoder or its depth limit was needed for Lean.

## Remaining integration

The adapted package uses the original Ibex VM, heap, value and platform
APIs. Reload can request VM operations through a synchronous controller
that uses root slots and detached local frames. It never needs a K
pointer into the moving heap. The live worker and service still need
their own asynchronous completion and ownership protocols.

The synchronous protocol now covers surface_js.rs and wire.rs. K
controls installation, generation cleanup, callbacks, wire traversal
and errors. The host performs individual heap and terminal operations,
retains opaque objects and lends storage. The checks use real Ibex
values and the terminal store. They do not prove behavior under arbitrary
VM allocation failure. Single K slices still have a u32 length. Tests
did not allocate a 4 GiB string, frame or Plan value.

## Serve group

The two tests in tests/serve_integration.rs are under
`#![cfg(feature = "net")]`. The first real exchange starts with
`TcpStream::connect(("127.0.0.1", port)).expect("connect loopback")`.
Running `cargo test --locked --offline -p exact-tui-stub --features net --test serve_integration`
would therefore use the network. The lane prohibits that operation.
No TCP exchange was attempted. The private oracle exercises admission
and budget behavior without transport. The default VM now installs the
methods via K. The queue probe uses real atomic counters and locks.
The retirement probe uses live Ibex roots and in-memory Tokio channels
without a runtime thread. The outbound probe checks producer-side
drop, charge and close behavior, including a disconnected receiver.
It cannot cover a delayed handshake,
an HTTP body read or cancellation during an in-flight write.
None of the Tokio, Hyper or VM
lifetimes can be replaced by an integer slot alone.

For the minimal binding probe run `laser check listener.lsrk` on

```
extern fn tui_listener_poll(slot: u32) -> u32
```

The parser reports `listener.lsrk: K line 1: expected fn or pub fn`.
A listener provider and a reentrant JS owner would have to implement
the outstanding completions. The restricted tests and those host
effects keep serve_js.rs and net_rt.rs partial and the test file
untouched. The helper module now passes its linked comparison through
a request controller without a live TCP exchange.

## Kernel group

The original kernel actor calls vm.pin_host_root and resolves external
ArrayBuffer cells under a deadline. An integer handle does not establish
a live GC root. Reproduce the missing K binding by checking actor.lsrk.

```
extern fn tui_actor_raster(vm: u32, deadline: u64) -> u32
```

The result is `actor.lsrk: K line 1: expected fn or pub fn`.
The VM owner must supply execution, reentrant exceptions, pinning and
a transferable actor mailbox. The parent adapter replaces numeric,
capacity and streak decisions. The original host still renders images.
The test cases cannot be credited as fully replayed by those decisions.

## Build group

The original build binary invokes ibex_compile and the supervisor
recompiles and spawns the development executable. No K provider in
the joined tree supplies its bytecode or child lifetime. Reproduce the
binding gap with laser check compiler.lsrk containing this line.

```
extern fn tui_compile(entry: u32) -> u32
```

It prints `compiler.lsrk: K line 1: expected fn or pub fn`.
The original IPC decoder uses serde_json::from_slice into WireHeader
before dispatching the compiled plan and bytecode. To see the remaining
Rust work, feed decode_frame the four bytes 00 00 00 00. Framing succeeds
in K, then the original JSON decoder rejects the empty document. There
is no K WireHeader codec on this path. The shared WireHeader and
WireDiag rows hold decoded values. K now validates and owns the plan
and bytecode after header decoding. The original serde calls,
compiler and process supervision still keep their files partial.

## Worker group

The concrete worker dependency is dispatch_promise_hook in worker.rs.
A pending Promise owns capability, source and VM root state. Invoking a
settlement hook must reenter that VM and deliver the exact same ticket.
Running laser check promise.lsrk on the following file gives
`promise.lsrk: K line 1: expected fn or pub fn`.

```
extern fn tui_dispatch_promise(root: u32) -> u32
```

The two tests in tui_integration.rs instantiate the JS worker. For
example the post-burst settle path needs the live Promise bridge. The
host still supplies its root registry and thread transport. Replacing
the refresh decisions does not replace that worker.

## Driver and executable group

Run laser check stage.lsrk with the following declaration.

```
extern fn tui_stage_swap(plan: u32, generation: u64) -> u32
```

The compiler prints `stage.lsrk: K line 1: expected fn or pub fn`.
dev_driver.rs commit_swap consumes a staged plan and transfers live
host and VM state. A scalar command cannot supply that ownership
transfer without the terminal and worker providers. The executable's
run_tui also needs the Ibex standalone payload and terminal host.
The default reload integration tests still execute those Rust paths.
The adapter can select rollback without replacing those paths.

## Reproducing the dependent gate

Run cargo metadata --locked --offline --no-deps --format-version 1 at
the Rust pin. Select every package whose dependencies contain a name
equal to exact-tui-stub. The result is empty. The root check stores
that list in evidence.json under rung3.dependents.

## Friction on compiler update 6

A borrowed record arena with arena_new(1) refused the first 12-byte
TuiText row. The three-arm test printed `FAIL test_tui_text_refusal`.
The corresponding bounded test now uses arena_new(12). A row-count
constructor would express the intended one-row bound. The first
combined test also printed `[LSR1003] aliasing conflict on ends`.
A separate fixed array for the initial loan avoids mutating it
while its view is live. Reuse after the last read would simplify it.

The VM declarations above are historical probes for direct binding.
The helpers now return operation tags and accept completions. No
direct K callback into Ibex is required to implement those helpers.
The live VM remains the host provider. Only the two TCP integration
tests require a network-permitted run.

## Shared state after update 6

SEAMS.tsv records the initial partial consumers and keeps their line
counts fixed. At that stage 60 published owners supplied storage, identity checks
and callback selection for the group implementations. A worker ticket
row alone cannot resolve a Promise. The caller still needs the provider
to trace the object, deliver the completion and wake the event loop.
NEEDS.md identifies each provider, operation and affected source.
The remaining local work includes wiring these owners into the live
groups, implementing the complete IPC codecs and moving host decisions
out of the remaining adapters. The inability to import an edited arena
across a sibling call no longer blocks this work.


## Compiler update 7

The current sibling calls import TuiReloadDiagnosticRow with its nested
TuiDiagnostic. The seven-word descriptor plus a byte loan avoids
passing heap-owned strings in a public record. The registration test
needed explicit parentheses around the shifted result before comparing
it. Without them the compiler returned LSR0010. A diagnostic that names
the two operators would make this easier to correct.

The unextended update 7 run raised seven recorded Lean approval counts
and left 67 unchanged. None fell. The check rejects an invalidated
entry, an incomplete entry list, a zero-test entry or a fuel failure.
