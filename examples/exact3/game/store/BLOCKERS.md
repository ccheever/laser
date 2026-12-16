# game-store-lead

## Update 7, pin 3214567e

### Listed component identity

[GsListed](shared/listed.lsrk) carries the macro's list, id, index and class, a schema identity and a separate concrete type key. K registers and binds descriptors. The store now imports the list-base calculation. Rust owns the sealed marker, the TypeId comparison in Store::slot, static names and generic dispatch. A K record by itself cannot establish that a Rust type implements Component. The native adapter still accepts existing manual implementations with the same slot and TypeId.

### Fewer proofs in the root after moving list lookup

Lean reports 518/711 sites on the joined entry and 458/616 on each portable target. I repeated verification after restoring only the body of gs_listed_slot from ce38419cb1 in the staged root and removing its new import. The same compiler then approved 523/718 and 463/623, exactly the Update 6 counts. The seven sites now live in [shared/listed.lsrk, lines 18–25](shared/listed.lsrk#L18). The two residual arithmetic checks on the subtraction and addition moved to lines 24 and 25. The root gained no residual sites. Direct [provider verification](shared/listed-proofs.json) approves 8/12 sites per target, including the five that moved. Line 41 retains two more subtraction checks when comparing bases. All four checks stay enabled.

### Ownership probes on the current compiler

I reran the generic, call, guard and loan examples under [group reproductions](#group-reproductions-on-2f0700f0) and the callback field and empty suffix examples below. A named concrete K callback is supported. A standalone function parameter without a concrete call gives LSR0105, `choose needs a concrete call with a named K function`. The callback field is still rejected with `expected one typed field per line`. The generic signature fails at line 1. LSR1001 still refuses a guard containing a borrowed slice and LSR1002 refuses a returned view without a project root. The mutable suffix still gives LSR0105. Local numeric scratch arrays can now contain nested records. Their loan ends with the call.

## Update 6, pin 335a4d45

The earlier compiler notes below describe the pins shown at the time. Nested numeric record imports now pass for all 39 eligible records. GsProgress embeds the GsStatus sum and remains private. The four dynamic arena replays build and run inside a Wasm invocation. The shared record and edit operations for table loans are in [shared/loan.lsrk](shared/loan.lsrk). The paged cursor resolves a span by offset and keeps the Rust reference at the ABI.

### Provider adoption by game/core

The new [providers](EXPORTS.md#interfaces-for-gamecore) can share numeric values, immutable byte ranges and versioned handles. This does not solve storage of an arbitrary Rust type. A row that contains pointers, uninitialized padding or drop glue needs its own projection and typed operations. The [query provider](shared/core/fetch.lsrk) completes a detached read and releases before a foreign callback can unwind. A live foreign writer still requires a guard in the language that owns the callback. The [staging provider](shared/core/detached.lsrk) handles six concrete scalar codecs. For a compound value the owner provides its typed projection and the decoder's final cursor. The outstanding data interfaces are in [NEEDS.md](NEEDS.md).

### Registered callbacks and retained views

Save each example in its own file and run `"$LASER" check file.lsrk`. The following concrete callback passes.

```
fn run(op: fn(u32) -> bool, value: u32) -> bool:
	return op(value)
fn valid(v: u32) -> bool:
	return v!=0
pub fn gs_validate(x: u32) -> bool:
	return run(valid, x)
```

A field for a callback registered by a component type is rejected at line 2 with `expected one typed field per line`.

```
pub record Registry:
	copy_page: fn(u32) -> bool
```

Select closed K operations by tag. An arbitrary Rust caller can also provide a captured closure, a type with padding, or a destructor that calls back into the store and panics. A byte arena cannot safely read the padding or transfer pointer provenance. The generic, guard and loan examples below still fail under 335a4d45. A record containing a slice gives LSR1001. A returned slice without a projected root gives LSR1002. The standalone call example now gives LSR0105 because a function parameter needs a concrete named target. This affects the remaining registered clone, drop, encoding, comparison, borrowing and visitor operations in [SEAMS.tsv](SEAMS.tsv).

### Writable empty suffix

The following call produced LSR0105 because tail returns Slice[u64] while the parameter needs MutSlice[u64].

```
fn fill(edit marks: Slice[u64]) -> bool:
	return marks.len==0
fn example() -> bool:
	var a: FixedArray[u64, 64]=fixed_new()
	return fill(edit marks: a.as_mut_slice().tail(64))
```

A zero-length FixedArray is rejected. The shared publication operation takes a tracking flag. Rust release builds forward an empty marks slice, and the K client verifies the no-tracking path without acquiring a writable empty suffix.

## Friction

### History owner imports and schema access

Joining the [history owner](store/history_owner.lsrk) first stopped at `unresolved column.lsrk import gs_column_turn`. The driver only indexed shared providers. The same group also imports bind.lsrk from the [schema owner](store/schema_owner.lsrk). I wanted both owners to use their ordinary imports unchanged. The driver now verifies the public symbols in each sibling provider before joining it once. The [minimal owner and provider](#owner-imports-on-3214567e) show the remaining compiler restriction.

Once those imports resolved, the combined Rust check raised E0615 at holds.rs line 84. The holds adapter expected a field named fallback. After the schema conversion the column reads the edge through `fallback()`. The lead's generated adapter uses the accessor and retains the references to the schema. Typed page lifetimes and release during an unwind still need the host.

### Lifetime of a column lookup

The [typed lookup](oracle/identity/columns.rs) can return the original via, term or fallback reference within a shared Store borrow. The [minimal escaping client](oracle/identity/escape.rs) tries to return the result of `root.probe(2)` from a function that drops root. Rust rejects it with E0515. The combined check compiles this control against the pinned store with `--emit=metadata` and checks the diagnostic.

The current hold stack lives in a column. Retaining a borrowed view of its own store across calls still needs a lifetime that the stack can express. Rebuilding a pointer from a numeric K column ID would not supply that lifetime. The live adapter keeps the caller's original roots. The [K loan reproducer](#loan) shows the separate restriction on returning a view.

### Owner imports on 3214567e

The new native identity client failed with `operations.lsrk: owner dependencies must contain only public records and imports`. A normal client imports these operations directly. See the minimal [provider](oracle/repro/owner_import/offset.lsrk) and [owner](oracle/repro/owner_import/table.lsrk). Run from this crate with a scratch output directory.

```sh
"$LASER" build oracle/repro/owner_import/table.lsrk --owner Table --release --lean --static-lib "$TMPDIR/table.a" --emit-abi "$TMPDIR/table-abi" --json
```

The minimal pair fails at the import on line 1 with the same diagnostic. Putting offset in the owner file passes with 1 of 1 sites approved. The combined driver resolves the public names, joins one copy of the provider and builds the generated binding in scratch. Direct function imports for owner builds would remove this join. Public records already work.

K can retain the spelling and coordinates of a source location. Returning the original Rust reference requires a [typed table](oracle/identity/witness.rs). A live column borrow also needs its owning table and guard for the full lifetime of any derived reference. The new registry supplies stable keys for the locations and component types. It cannot extend a column borrow or dispatch a foreign codec.

### Native owner binding generation invokes Rust on 3214567e

Save this as `owner_min.lsrk`.

```k
owner Store:
	count: u32=0

	fn read_count() -> u32:
		facets no_gc
		return count
```

Run `"$LASER" build owner_min.lsrk --release --lean --json --owner Store --static-lib store_min.a --emit-abi store_min_abi` with a logging wrapper for `rustc` on PATH. Laser invokes `rustc --edition=2024 --crate-name laser_owner --crate-type=lib --emit=metadata`. Refusing that call reports `native K build: Rust binding failed to compile`. Omitting `--emit-abi` reports `native K build: missing --emit-abi directory`. A native owner export mode without host binding generation would let us produce that archive in a K-only build. For now we compile all owner declarations inside the joined K program and exercise the generated bindings separately in the full suite.

### Importing the complete record set on 3214567e

Run the two [status and progress files](#public-nested-records-and-sums) below through `"$LASER" check progress.lsrk`. I repeated this with just Done, Absent and the status field. The provider failed with `[LSR0203] Error line 4:1 (28..50): public record GsProgress needs a nonempty Copy layout with fixed-width numbers, bool or public record fields`. Importing it failed with `public symbol status.GsProgress cannot be imported into K because this declaration is outside the supported import surface`. A private GsStatus still works inside its defining module. A public sum with the declared variant order would allow GsProgress to cross the same boundary intact. Changing status to a numeric field would break the frozen interface.

Every other record now crosses the boundary, including the formerly blocked nested declarations. The joined fragment still provides the sum and its enclosing record, the host ABI entry points and private implementation helpers. The new callback operations import GsHandle, GsSpan and GsProjection directly. The [generic and callback reproducers](#group-reproductions-on-2f0700f0) and [current results](#ownership-probes-on-the-current-compiler) explain why projected operations do not dispatch arbitrary Rust methods. The first callback test also used `out` as a local name and got `[LSR0002] expected binding name`. Renaming that local fixed the test.

* The first isolated audit of base/page/lifecycle.lsrk raised `AssertionError: base/page/lifecycle`. The wrapper assumed every nested page source was an owner. It now selects the normal portable inputs for this file. The rerun rejected all 16 changes.
* Calling gs_page_next from a refused load had been incidental to the previous clone path. A trace without that marker ended with `test result: ok. 1 passed`. The page rehash test uses the real scan. The tests now check this call and the new lifetime operations separately.

* Before dc92ac9b a standalone types.lsrk gave `types.lsrk: K: expected a nonempty function or block`. Update 1 accepts a declaration-only provider, tested separately below.
* One replay of Rust tests/tools.rs used `for i in 0..<data.len/8:` with two little-endian word reads in its body. All three test arms passed, then the Wasm build said `error: wasm32 Lean certify gate failed (0/7 sites Lean-certified)`. Verify reported `replay.function 1 failed Lean cutpoint check` and function 2. Naming `let count=data.len/8` before `for i in 0..<count:` passed. I wanted the original range and a diagnostic at that expression.
* The stock macOS archiver rejected `ar rcsD` with `illegal option -- D`. The first driver used the installed llvm-ar through a scratch symlink. On 378c10b8 the joined native library builds with the system archiver.

### Reading a directory length inside a loop bound

On 378c10b8, save this as header-index.lsrk and run `"$LASER" verify header-index.lsrk --target=wasm32 --lean --json`. The first word gives the logical slot count of a bounded table.

```
@export_abi
pub fn occupied(cells: Slice[u32]) -> u32:
	facets no_gc
	certify no_alloc
	var n: u32=0
	for i in 0..<cells[0]:
		if cells[i+1]!=4294967295: n+=1
	return n
```

I expected the immutable length expression above to work. The verifier returned `header-index.function 0 failed Lean cutpoint check` and 0 of 4 sites approved. Moving the read to `let used=cells[0]` immediately before `for i in 0..<used:` gave a successful check and 1 of 4 sites approved. The remaining checks stay live. The directory count and export now bind the arena length first, which produces the same scalar in the bounded version.

### Shift distance and a loop cutpoint in table decoding

On 378c10b8, `laser check shift-kind.lsrk` reports `[LSR0105] Error line 3:2 (70..99): binary operands have different integer types: u64 and u32` for the following mask.

```
pub fn mask(finish: u32) -> u64:
	let full: u64=18446744073709551615
	return full>>(63-(finish&63))
```

I wanted the inner subtraction inferred from finish. The current decoder gives the shift distance its own `let drop: u32=63-(finish&63)` and uses `full>>drop`.

The first inline maximum-index check in gs_replay_windows passed all three arms. The Wasm build reported `wasm32 Lean certify gate failed (59/165 sites Lean-certified)`. Verify named a cutpoint in gs_replay_windows and its generated caller. Calling the identical assertions in gs_window_limits before the loop let all the cases pass the gate and run under Node. A shorter test with just a literal header and a loop also passed, so I have no isolated trigger for that failure.

### Slice header in a precondition

For work.rs diagnostics the bounded queue stores its occupied count in word zero. On dc92ac9b this program failed with a populated header.

```
fn gs_take(words: Slice[u32], i: u32) -> u32:
	requires i<words[0]
	return words[i+1]

pub fn test_gs_slice() -> bool:
	var words: FixedArray[u32, 2]=fixed_new()
	words[0]=1
	words[1]=9
	return gs_take(words: words.as_slice(), i: 0)==9
```

`"$LASER" test precondition.lsrk` reported the following.

```
FAIL test_gs_slice: pilot=Err("Trap(ContractViolation { kind: \"requires\", detail: \"precondition failed on `gs_take`\" })") arm1=`test_gs_slice 4 0` arm2=`test_gs_slice 4 0`
```

I want to express the logical length condition directly. Passing the header as a scalar to gs_note_index and checking `requires i<n` preserves the condition and passes all three arms and Wasm. The earlier version of test_gs_queue failed on gs_tie_header with status 4 on Wasm too. On 378c10b8 this example instead produces `[LSR0107] contract expression cannot discard a call or checked read`. The scalar version still passes.

### Generic row lifecycle and callbacks

On dc92ac9bdf9c69cb80b57c2959c232341494323a, run `"$LASER" check key.lsrk`.

```
fn gs_key(row: u32, key: fn(u32) -> u32) -> u32:
	return key(row)
```

```
key.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

A second probe with `"$LASER" check clone.lsrk` gives the following.

```
fn gs_clone[T](row: T) -> T:
	return row.clone()
```

```
clone.lsrk: K line 1: use fn name(parameters) -> type:
```

Rust reduce.rs takes an arbitrary Fn over Q::Item and invokes Ord and Debug. page.rs stores type-specific clone, drop, shape and codec functions. The adapter can call Rust closures only on the Rust side. K can consume comparisons and decide the full winner and tie transition. A general store replacement needs checked specialization or a typed request and completion boundary that also represents reentrant and panicking code. No generic callback support is claimed. The same limit affects Bundle, dense slices, page derivation, watches, maps and data-dependent encoding.

### Retained loans

From guard.rs, dense.rs and paged_cursor.rs. With `"$LASER" check loan.lsrk` on the same pin the significant output follows.

```
record GsLoan:
	rows: Slice[u8]

fn gs_loan_len(loan: GsLoan) -> u32:
	return loan.rows.len
```

```
check loan.lsrk: FAILED (0.14 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..14): record `GsLoan` field `rows` stores a second-class view type (violates Law 1/2)
    hint: Store a value `Span` cursor or `Handle[T]` instead of a view.
```

GsRun and GsGuard carry handles. Revalidation suffices for closed K clients. The unmodified Rust surface still requires typed references stable until a guard drops, including unwinding during a callback. An ABI loan tied to a retained page and a checked release would let K expose those without a second backing store.

### Shared calls with a precondition on 2f0700f0

The earlier limits on argument and result records and explicit targets have been lifted for the sixteen eligible declarations. A remaining restriction affects both dense functions. Save these three siblings and run `"$LASER" check app.lsrk`.

```
// flat.lsrk
pub record GsSpan:
	first: u32
	count: u32
```

```
// span.lsrk
from "flat.lsrk" import GsSpan
pub fn gs_head(n: u32) -> GsSpan:
	requires n>0
	return GsSpan(first: 0, count: n)
```

```
// app.lsrk
from "flat.lsrk" import GsSpan
from "span.lsrk" import gs_head
pub fn gs_start(n: u32) -> u32:
	let s=gs_head(n:)
	return s.count
```

The compiler reported LSR0203, `shared records require a contract-free function with read-only inputs, plain integer records and no projections`. A second LSR0102 named gs_head. A control with only the requires line omitted passed. I want to keep the checks and import the record-valued function. The production driver leaves both dense functions and their contracts in the consumer. Public nested and sum fields still fail as described below. The later examples of first-generation target and flat return failures are historical.

### Record arguments after compiler update 1

The flat record import feature leaves some calls local. GsColumn contains a GsTable and GsSpan, and the codec calls take GDReader. A smaller case of the latter on dc92ac9b uses `"$LASER" check record_user.lsrk`.

```
// record_call.lsrk
record GsId:
	id: u32

pub fn gs_id(x: GsId) -> u32:
	return x.id
```

```
// record_user.lsrk
from "record_call.lsrk" import gs_id
pub fn gs_start(n: u32) -> u32:
	return gs_id(n)
```

```
check record_user.lsrk (2 modules): FAILED (0.41 ms, 1 diags, 0/0 checks deleted)
record_user.lsrk:   [LSR0203] Error line 1:1 (0..36): public symbol record_call.gs_id cannot be imported into K because argument 1 is neither a scalar nor a slice
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
```

The import fails before checking the caller. A shared nominal argument and result would allow separate builds. Update 3 allows this for shared public integer records under the restrictions above.

### Public nested records and sums

With dc92ac9b the provider can hold private types. Making the outer record public fails at its first noninteger field. Here are two independent providers.

```
// nested.lsrk
record GsSpan:
	first: u32
	count: u32
pub record GsShape:
	terms: GsSpan
```

```
// status.lsrk
sum GsStatus:
	Done
	Absent
pub record GsProgress:
	status: GsStatus
```

```
// nested_user.lsrk
from "nested.lsrk" import GsShape
pub fn gs_header(n: u32) -> u32:
	return n
```

```
// progress.lsrk
from "status.lsrk" import GsProgress
pub fn gs_progress(n: u32) -> u32:
	return n
```

Both `"$LASER" check nested_user.lsrk` and `"$LASER" check progress.lsrk` report `public record fields require a fixed-width integer`. This stops 23 records with record fields and one with a sum field. A transitive public type graph would permit sharing GsShape and GsProgress. For now their layouts stay with the code that needs them.

### Record results

```
// flat.lsrk
pub record GsSpan:
	first: u32
	count: u32
```

```
// result.lsrk
from "flat.lsrk" import GsSpan
pub fn gs_make() -> GsSpan:
	return GsSpan(first: 2, count: 3)
```

```
// client.lsrk
from "result.lsrk" import gs_make
pub fn gs_use() -> u32:
	return gs_make().count
```

`"$LASER" check client.lsrk` reports `[LSR0203] Error line 1:1 (0..33): public symbol result.gs_make cannot be imported into K because its result is not scalar`. On 378c10b8 the same LSR0203 is accompanied by `[LSR0102] unknown K function gs_make`. The store needs this form for marks and dense spans. Update 3 permits these results on eligible calls.

### Targets with imports

Use flat.lsrk above and this consumer.

```
// app.lsrk
from "flat.lsrk" import GsSpan
pub fn test_gs_import() -> bool:
	let s=GsSpan(first: 3, count: 5)
	return s.first+s.count==8
```

`"$LASER" test app.lsrk` passes all three arms. Both `"$LASER" build app.lsrk --target=wasm32 --release --lean -o x.wasm` and `"$LASER" verify app.lsrk --target=native64 --lean` give `--target requires a standalone K or Beam source file`. Keep the standalone target checks and Wasm suite. A module graph taking the same explicit targets would remove the second build form.

### Owner loan length on native

In src/work.rs, Work::note_tie accepts a Rust String. On 2f0700f0 save this in request.lsrk and run `"$LASER" build request.lsrk --owner Queue --release --lean --emit-abi request --static-lib librequest.a`.

```
owner Queue:
	bytes: u64=0

	fn put(key: Slice[u8]) -> u64:
		facets no_gc
		bytes=as_u64(key.len)
		return bytes
```

The build succeeded. In request/request.rs the generated check is `if arg_key.len() > i32::MAX as usize { return Err(Error::Bounds); }`. GsWork has the same check on gs_note and gs_copy. A standalone `@export_abi` function returning `as_u64(key.len)` instead uses `u32::try_from(key.len())`. I wanted matching checked loan ranges and a way to own a segmented text buffer with a u64 byte total across calls. A key above 2,147,483,647 bytes or a queue crossing the u32 text range can exceed the current representation on a 64-bit host. This is a generated-code observation. I did not allocate a multi-gigabyte string. The work row remains partial. Public list lookup already passes short consecutive loans.

### Wasm checked products

In src/column_stats.rs, written bytes use saturating_mul. Reproduced on dc92ac9b using `"$LASER" build mul.lsrk --target=wasm32 --release --lean -o mul.wasm`.

```
@export_abi
pub fn gs_mul(a, b: u64) -> u64:
	if a==0: return 0
	if b>18446744073709551615/a: return 18446744073709551615
	return a*b
```

```
wasm32 clang failed (exit status: 1):
wasm-ld: error: $LANE_ROOT/scratch/--faef5c.o: undefined symbol: __multi3
clang: error: linker command failed with exit code 1 (use -v to see invocation)
```

A wrapping product after the overflow guard gave the same link failure in the store. I wanted a direct saturating multiply. K now multiplies two pairs of 32-bit limbs after checking the high halves. The first seeded high-product mutation survived because half the test widths never exceeded 64 and the rest were also small. Seven more inputs now include 2^32 times 2^32, a saturating subpage count and a binary32 midpoint plus or minus one. The mutation fails with them.

On 2f0700f0 the same command with just `return a*b` in the body builds a 1,061-byte Wasm module. The guard above still gives `wasm-ld: error: … undefined symbol: __multi3` followed by `clang: error: linker command failed with exit code 1`. Replacing only the last line with `return a*%b` also fails. A second probe using the guarded product in gs_stats_product passed the four statistics entries on optimized native, ASan/UBSan and Pilot and failed the Wasm link with the same symbol. The store keeps its limb implementation for saturation and checked occupancy. The wanted operation is a product and an overflow bit, including a distinct success at u64::MAX.

## Dynamic page pool on Wasm

Rust page.rs uses Vec<u32> for a per-kind slab. The K owner uses an Arena[u64] with links in retired slots. Native Lean and the three-arm smoke case succeeded. The freestanding build on dc92ac9b lacks the arena runtime. A slice loan from an arena also fails (`[LSR0107] Error line 9:2 (191..233): unknown Arena method as_mut_slice`). Need a freestanding allocation contract, with recoverable growth failure. No hand-written C allocator or Rust state machine substituted. The base replay remains independently runnable on Wasm.

```
@export_abi
pub fn gs_arena(n: u32) -> bool:
	var a: Arena[u32]=arena_new(0)
	return a.push(n)
```

```
"$LASER" build arena.lsrk --target=wasm32 --release --lean -o arena.wasm
wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^~~~~~~~~~
<stdin>:1302:21: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ^~~
      |                     l_0
<stdin>:1301:34: note: 'l_0' declared here
 1301 | uint32_t laser_gs_arena(uint32_t l_0, bool *out_ret) {
      |                                  ^
<stdin>:1302:24: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                     ~~~^~~~~
<stdin>:1302:38: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ^~~
      |                                      l_0
<stdin>:1301:34: note: 'l_0' declared here
 1301 | uint32_t laser_gs_arena(uint32_t l_0, bool *out_ret) {
      |                                  ^
<stdin>:1302:41: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                      ~~~^~~~
<stdin>:1302:52: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ^~~
      |                                                    l_0
<stdin>:1301:34: note: 'l_0' declared here
 1301 | uint32_t laser_gs_arena(uint32_t l_0, bool *out_ret) {
      |                                  ^
<stdin>:1302:55: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                    ~~~^~~~
<stdin>:1302:66: error: use of undeclared identifier 'l_1'; did you mean 'l_0'?
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ^~~
      |                                                                  l_0
<stdin>:1301:34: note: 'l_0' declared here
 1301 | uint32_t laser_gs_arena(uint32_t l_0, bool *out_ret) {
      |                                  ^
<stdin>:1302:69: error: member reference base type 'uint32_t' (aka 'unsigned int') is not a structure or union
 1302 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |                                                                  ~~~^~~~~
<stdin>:1304:5: error: call to undeclared function 'laser_arena_init'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1304 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |     ^
<stdin>:1304:23: error: use of undeclared identifier 'l_1'
 1304 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                       ^~~
<stdin>:1304:29: error: use of undeclared identifier 'LaserLayoutDesc'
 1304 |     laser_arena_init(&l_1, (LaserLayoutDesc){ (uint32_t)sizeof(uint32_t), (uint32_t)_Alignof(uint32_t), NULL }, (size_t)(0u));
      |                             ^~~~~~~~~~~~~~~
<stdin>:1305:11: error: call to undeclared function 'laser_arena_push_u32'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1305 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |           ^
<stdin>:1305:33: error: use of undeclared identifier 'l_1'
 1305 |     l_2 = laser_arena_push_u32(&l_1, (uint32_t)(l_0));
      |                                 ^~~
<stdin>:1306:5: error: call to undeclared function 'laser_arena_drop'; ISO C99 and later do not support implicit function declarations [-Wimplicit-function-declaration]
 1306 |     laser_arena_drop(&l_1);
      |     ^
<stdin>:1306:23: error: use of undeclared identifier 'l_1'
 1306 |     laser_arena_drop(&l_1);
      |                       ^~~
16 errors generated.


```

## Arena budget parity, dc92ac9b

The page.rs slab needs atomic allocation refusal. In scratch run `"$LASER" test limit.lsrk` on the file below.

```
pub fn test_gs_limit() -> bool:
	var slots: Arena[u64]=arena_new(8)
	if not slots.push(1): return false
	return not slots.push(2)
```

```
  FAIL test_gs_limit: pilot=Ok(1) arm1=`test_gs_limit 0 0` arm2=`test_gs_limit 0 0`
3-arm parity test limit.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 479.75 ms
```

The first page suite passed five of six tests and printed `FAIL test_gs_reserve: pilot=Ok(1) arm1=test_gs_reserve 0 0 arm2=test_gs_reserve 0 0`. The generated native arena starts with inline capacity and checks its budget on growth. I wanted a byte budget consistent for every push. K now checks an explicit logical limit before growing. Keep the original one-slot refusal and reuse assertion and exercise actual growth refusal at 1024 bytes separately.

Update 2 fixed the native budget. At the transition the capacity mutation unexpectedly passed, `"ok":true,"passed":7,"failed":0`. The eight-byte arena already denied a second push, so it could mask a bad logical limit. An extra growable-arena test with a logical limit of one now kills this mutation independently. Both original refusal tests remain.

## Further friction

On dc92ac9b the parameter list `edit pool, spare, pooled: u32` in a slab operation makes only pool mutable. Assigning spare or pooled caused LSR0103/LSR0107 errors. I wanted the modifier to cover the group. K now uses `edit pool: u32, edit spare: u32, edit pooled: u32`.

## Slice header in a loop invariant

In the bounded version of holds.rs the release trims the term suffix. On dc92ac9b the original dynamic arena loop verified. Using the same invariant on the first word of a slice caused `error: wasm32 Lean certify gate failed (120/175 sites Lean-certified)`. A minimal example with `"$LASER" verify invariant.lsrk --target=wasm32 --lean` follows.

```
fn gs_truncate(edit terms: Slice[u32], n: u32) -> bool:
	facets no_gc, fuel
	while terms[0]>n:
		invariant terms[0]>=n
		terms[0]-=1
	return true

@export_abi
pub fn gs_finish(edit terms: Slice[u32], n: u32) -> bool:
	facets no_gc, fuel
	certify no_alloc
	return gs_truncate(edit terms:, n:)
```

```
  K_ALLOC_UNKNOWN  gs_finish → gs_truncate → unknown provider  (invariant line 4:3 (97..118))
  the provider has no checked allocation bound
  use a provider with a checked contract
  invariant.gs_finish (function 1), declared on K line 9: failed certify no_alloc (includes callees)
  LEAN CERTIFY_FAILED (9.38 ms, 3/6 sites Lean-certified, fail-closed mask applied)
```

I wanted the invariant on a length field to have no allocation effect. K can truncate a buffer of u32 terms by publishing its new length directly. That change kept the no_alloc contract and passed the replay.

## Workaround update

After WORKAROUNDS.md appeared I tried caller-supplied slice storage for both arenas. The driver now tests the same transitions with K storage helpers for bounded u64 page counts and nine-word hold records. The seven page and six hold tests pass on Wasm. The dynamic owner builds still require a native runtime. Workaround 01 also identifies an eq_at call in the adjacent vendor/data/about.lsrk copy. That file stays unchanged and is outside every compiled join here. The driver checks the joined declarations for duplicates.

## Typed results and drop on the host

Sparse::entry returns a mutable option in its own page. A smaller shared result has no corresponding source type. In scratch on dc92ac9b, run `"$LASER" check typed_return.lsrk`.

```
fn gs_row(values: Slice[u32], i: u32) -> &u32:
	return &values[i]
```

```
typed_return.lsrk: K line 1: [LSR0005] expected type; found `&`
```

For the page release callback in page.rs, run `"$LASER" check foreign.lsrk`.

```
extern fn gs_host_drop(row: u32) -> bool
pub fn gs_destroy(row: u32) -> bool:
	return gs_host_drop(row)
```

```
foreign.lsrk: K line 1: expected fn or pub fn
```

The first needs a typed result loan tied to a live storage handle. The second needs checked native dispatch and cancellation if the destructor unwinds or reenters. In this port K requests physical destruction after the final release and waits for a separate completion. The Rust shim still owns every initialized native value. This works for the scalar reference state. A Rust `&mut Option<T>` or an arbitrary row `Deref` can escape that call and be edited without another call into K. A separately maintained array of K copies would cease to be authoritative.

## Remaining ownership by file

These limits concern faithful replacement of the open Rust interface and its state. Closed specializations and additional transitions are possible. The listed partial rows have their specific retained responsibilities in their group ledgers.

| Files relative to game/store | Missing part |
|---|---|
| src/component.rs, src/work.rs, src/reduce.rs | Type registration, static names and debug locations live in the host. Rust retains the Rc work handle and static source locations. GsWork owns counter storage, settings, queued entities and UTF-8 keys. User-defined key extractors, comparisons, Debug and the lifetime of the winning row need typed dispatch. |
| src/page.rs, src/column.rs, src/lib.rs, src/capture.rs, src/staged.rs | The K directory owns slot ids and snapshot copies. The host still supplies aligned initialized payloads, heterogeneous row construction, Clone, Drop and Bundle callbacks. Restore and staged publication must retain real rows during unwinding and poison the store on a failed cleanup. A slot index alone cannot replace a live Rust value. |
| src/column/codec.rs, src/column/derive.rs, src/watch.rs, src/column/marks.rs, src/marks.rs | A typed row codec or user-supplied picker may invoke arbitrary code. Stamp storage, fallback iterator loans, encoding before and after a write and the exact caller during unwinding depend on that column lifetime. The game/data snapshot has fixed codecs and hashing, with no general Data or Shape::render implementation for user types. |
| src/guard.rs, src/holds.rs, src/pages.rs, src/lending.rs, src/query.rs, src/dense.rs | References, other-row readers and possibly mutable slices under live column holds. A safe host callback must neither outlive its hold nor alias a reader over the same row, including an early exit. K has the conflict state but lacks those typed loans. |
| src/refusal.rs | K selects codes and constructs messages and receipts. Source locations, raising a Rust panic and delivery through the host refusal channel are host effects. The receipt was compared with Refusal::write, with no delivery runtime test. |
| src/sparse.rs, src/staging.rs, src/prepared.rs, src/indexed.rs, src/indexed/bands.rs | Entries return references into generic storage. Sorting, removal, settle and rollback invoke arbitrary Key, Ord, Clone, Default and Drop, including callbacks on live values. The supplied data index does not transport these Rust keys and references. No u64-only map is counted as their replacement. |
| src/paged.rs, src/paged_difference.rs | Shared typed leaves, guard writes and retained slices need the row ABI. Canonical differences additionally require rendering arbitrary declared shapes. |
| examples/limits.rs, examples/paged_bars.rs | The limit entry points use shared typed blobs and the full dynamic Wasm store. The timing example compares typed PagedVec and Vec on the host clock, including slice guards. |
| tests/dense.rs, tests/derive.rs, tests/paged_sound.rs | The 16, 9 and 2 native cases respectively reached K. Four additional cases need [Miri to reject invalid references](#expected-miri-refusals-through-the-store-abi). |
| tests/common/padded.rs | This fixture supplies the padded row to tests/paged_cursor.rs and tests/paged_sound.rs. The second paged Miri case still needs that row. See [padded rows](#padded-and-pointer-bearing-rows) and the Miri reproducer below. |

### Fallback negative control

The [supplemental holds replay](holds/oracle/delivery/evidence.json) now supplies both literals to K. The original Rust-only test remains useful as a negative control in the combined suite.

After a root check, take the executable path from the `Running tests/fallback.rs` line of `scratch/store-joined-check/integrated.log`. In the adapted store directory run

```sh
STORE_TEST_PROBE=trace "$fallback_binary" --test-threads=1 --nocapture --exact seeded_the_replaced_sentences_are_refused
```

The result is one pass and no `K_REACHED` line. At tests/fallback.rs:557 the test calls only its own Rust helper `names_both` and inspects the errors. The dash in [the holds plan](holds/oracle/cases.tsv) requires that result. Changing the test or adding an unrelated call would defeat the purpose of the control.

### Example entry points

For examples/limits.rs, start with the exported `hash_limit`. Both calls to `hash_large_shared_rows` retain typed rows across the hash. The [dynamic page pool](#dynamic-page-pool-on-wasm) and the [generic row](#generic) examples isolate the storage and type requirements. The native tests of the shared limit inputs do not execute these Wasm exports. For examples/paged_bars.rs, the first read loop keeps a slice from `read_page` and the first write loop holds a `write_page` guard while mutating each element. The [guard](#guard) and [loan](#loan) snippets isolate those requirements. A host driver would still have to measure the median of 11 samples using Instant and the original Vec baseline.

## Group reproductions on 2f0700f0

Save each snippet separately and run `"$LASER" check file.lsrk`. These show which parts of the Rust interface cannot be expressed directly. A span or index works for internal state. Returning a borrowed value by projection requires an input loan with the correct lifetime.

### generic

```
fn copy_value[T](value: T) -> T:
	return value.clone()
```

```
generic.lsrk: K line 1: use fn name(parameters) -> type:
```

### call

```
fn choose(key: fn(u32) -> u64, id: u32) -> u64:
	return key(id)
```

```
call.lsrk: K line 1: [LSR0005] expected type; found `fn`
```

### guard

```
record Guard:
	rows: Slice[u8]

fn count(g: Guard) -> u32:
	return g.rows.len
```

```
check guard.lsrk: FAILED (0.34 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..13): record `Guard` field `rows` stores a second-class view type (violates Law 1/2)
    hint: Store a value `Span` cursor or `Handle[T]` instead of a view.
```

### loan

```
fn lend(rows: Slice[u8]) -> Slice[u8]:
	return rows
```

```
check loan.lsrk: FAILED (0.25 ms, 1 diags, 0/0 checks deleted)
  [LSR1002] Error line 1:1 (0..38): function `lend` returns a second-class view without exactly one `project` root parameter (found 0; Law 1a)
    hint: Mark exactly one `in`/`inout` parameter `project`, or return a value `Span`/`Handle[T]`.
```

### Index

The generic and call examples block arbitrary keys, comparison and fallible rebuild callbacks. The guard and loan examples apply to typed sparse leaves and indexed references. Returning handles alone changes the Rust caller contract. The band and arrival inputs now run through K with the typed storage in Rust.

### Holds

The guard and loan examples preclude storing the Rust row loan inside a movable K guard that remains valid while another operation replaces a page. The call example applies to typed equality and the refusal delivery hooks. Rust still controls drop during unwinding. The native shape and lending tests run across that boundary. See the separate fallback control above.

### Store

The generic, call and guard snippets apply to heterogeneous bundle insertion, callbacks, drop and fallback row ownership. See also the retained page and typed drop reproductions above. K chooses whether a binding is legal. Rust still supplies layout, class and reference counts, finds incoming edges, owns allocation and invokes typed code during replacement. The native tests exercise the K decisions in that arrangement. The Miri test still needs interpreter support.

### Save

The generic and call examples apply to type-specific codecs and staged row moves. An incoming table retains typed pages across the operation, which also needs the drop and retained loan interfaces above. The span and staging tests exercise K with Rust codecs. The limits example also requires dynamic Wasm allocation. The LaserArena reproducer applies to them.

### Shortening a writable watch loan

```
fn clear(edit keys: Slice[u32]) -> bool:
	if keys.len!=0: keys[0]=0
	return true

fn call_clear() -> bool:
	var keys: FixedArray[u32, 64]=fixed_new()
	return clear(edit keys: keys.as_mut_slice().take(4))
```

In the watch replay this produced LSR0105, expected MutSlice[u32], found Slice[u32]. Passing the used length separately and checking it against the entire mutable loan works. A writable prefix operation would keep that range in the type.

### Marks

The call and guard examples cover arbitrary whole-page predicates, transformations and callbacks that retain rows. The generic example applies to typed before and after encoding in debug watches. A row selected by a presence mask still needs its original layout and validity. The allocation and derivation tests also require these guard and unwind behaviors.

### Query

The call, loan and guard reproducers apply to Fetch, per-term lifetimes, lending callbacks and row slices. A plan can choose a run in K but cannot give out a typed Rust reference and prevent that reference from escaping a later page replacement. Reading a Copy component also needs the concrete layout. These operations remain in Rust for dense, shell and padded-row testing.

### Paged

The generic and guard examples apply to persistent leaves and PagedMut. The loan and call examples apply to returning references into shared leaves, lending mutable runs, computing user shapes and invoking visit callbacks. The host still materializes the field path and typed text. The delivery receipt path requires the complete generic row codec and dynamic Wasm owners. The timing example depends on these contracts. The two deliberate Miri violations remain unverified.

### Padded and pointer-bearing rows

The initialized byte arena in shared/slot.lsrk handles zero-byte rows and rows containing initialized bytes. An input such as the following Rust type can have padding and an embedded reference.

```
#[repr(C)]
#[derive(Clone, Copy)]
struct Borrowed {
    tag: u8,
    name: &'static str,
}
```

A borrowed Slice[u8] would assert that every byte of the object representation is initialized. It also loses the reference's provenance. A target-sized integer conversion cannot restore that provenance under the strict Miri checks in game/AGENTS.md. Keep the typed allocation and borrow in Rust until the owner supplies a typed layout or safe canonical encoding. The same boundary prevents handing owned values to an untyped byte copy. tests/common/padded.rs and the padded and zero-sized case in tests/paged_cursor.rs exercise this distinction.

## Expected Miri refusals through the store ABI

The [store witness](store/miri.json) at the integration merge now covers the current-copy alias from sound.rs in isolation. Four other Miri-only cases still need a working path through the affected operations. The following notes describe the earlier attempt through the native binding.

The native Rust suites exclude five expected undefined-behavior tests under `cfg(miri)`. They are the current-copy alias in tests/sound.rs, the premature present bit in tests/derive.rs, the shared mutable slice in tests/dense.rs and both live-reader invalidations in tests/paged_sound.rs. The project runs deliberate violations under Miri. Running those violations in an ordinary native process cannot establish the required interpreter failure. The padded Data fixture also appears in the second paged counterexample.

I tried the toolchain specified by game/scripts/miri, nightly-2026-08-21, against the generated binding after the root build. The shell initially reported `command not found: miri`. Invoking the toolchain's installed bin/miri directly resolved that. Save the following as miri.rs in scratch.

```rust
include!(env!("STORE_BINDINGS"));
fn main() {
    let mut layout = [0; 8];
    let _ = ffi::gs_page_layout(64, 8, 8, u64::MAX, &mut layout).unwrap();
}
```

Set STORE_BINDINGS to the generated store-joined-check/abi/store.rs. Run the toolchain's `miri --sysroot "$MIRI_SYSROOT" --edition 2021 miri.rs` with its matching Miri sysroot. On this Mac the first page layout call gives the following result.

```
error: unsupported operation: can't call foreign function `laser_gs_page_layout` on OS `macos`
```

This occurs before any incorrect reference use. The interpreter needs a way to execute the generated K library while preserving the provenance of its loans. The ledger withholds full-file credit for those four test binaries even after successful native replays. The native omission checks and the sanitizer build cannot establish the Miri verdict.
