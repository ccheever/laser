# Laser K workarounds for the Exact3 port

Each entry names a compiler limit, the K form that gets round it today, and a
snippet that compiles. The numbers match `COMPILER-REQUESTS.md` and the files
in `repro/`. Every snippet is a whole file that passes `laser test` on compiler
commits af0e038d and dc92ac9b; unless marked native only, it also builds with
`--target=wasm32 --release --lean`. Indentation is one tab per level.

Read the first section even if nothing has failed for you: those limits
produce no error.

## Silent wrong results: check your port for these

### 01. `eq_at` compares nothing unless the needle is a byte-string literal

`s.eq_at(off, word)` is correct only when `word` is written as `b"..."` at the
call. A parameter, a local, a constant, `x.take(n)` or `a.as_slice()` is taken
as an empty needle, so the call returns true for any bytes. Search your K for
`eq_at(` and replace every call whose second argument is not a literal with a
loop. A hyphen in the file name hides the constant case behind a C error (33).

```
// True when word equals the bytes of s starting at off. False, not a trap,
// when the window does not fit.
fn wk_eq_at(s: Slice[u8], off: u32, word: Slice[u8]) -> bool:
	facets fuel
	if off>s.len: return false
	let t=s.tail(off)
	if word.len>t.len: return false
	for i in 0..<word.len:
		if t[i]!=word[i]: return false
	return true

pub fn test_wk_differs() -> bool:
	return not wk_eq_at(s: b"other", off: 0, word: b"range")
pub fn test_wk_same() -> bool:
	return wk_eq_at(s: b"a range", off: 2, word: b"range")
pub fn test_wk_short() -> bool:
	return not wk_eq_at(s: b"ran", off: 0, word: b"range")
```

Cost: one helper per element type and a loop the Lean checker has to follow.

### 02. A call to a name that does not exist compiles and returns zero

`laser check`, `laser verify --lean` and `laser build --lean` accept a call to
an undefined function or method (`f64_floor`, `u32_to_f32`, `s.starts_with`, a
misspelt helper, a `std` function that was not joined in). The native result is
0, false or 0.0. There is no K form that avoids this; the defence is a test.
`laser test` shows `pilot=Err(...)` when the missing call's value is returned
or used in arithmetic, but a missing call used as a condition is false in all
three arms and the test passes. So give every call a test that fails if the
call returned zero or false. The builtins that exist are listed in
`crates/laser-ir/src/builtins.rs`. Floor, truncation and `u32` to `f32` are
not among them:

```
// Conversions the compiler has no builtin for, built from the ones it has.
// A misspelt or missing builtin is not diagnosed and yields zero, so test each one.
fn nb_u32_to_f32(n: u32) -> f32:
	return f64_to_f32(u32_to_f64(n))
// Truncation toward zero for |x| below 2^63; larger values are already whole.
fn nb_trunc(x: f64) -> f64:
	if x>=9223372036854775808.0 or x<=-9223372036854775808.0: return x
	return i64_to_f64(f64_to_i64_sat(x))
fn nb_floor(x: f64) -> f64:
	let t=nb_trunc(x)
	if t>x: return t-1.0
	return t

pub fn test_nb_cast() -> bool:
	return nb_u32_to_f32(5)>4.5 and nb_u32_to_f32(5)<5.5
pub fn test_nb_floor() -> bool:
	return nb_floor(3.5)==3.0 and nb_floor(-3.5)==-4.0 and nb_floor(-4.0)==-4.0 and nb_floor(0.25)==0.0
pub fn test_nb_trunc() -> bool:
	return nb_trunc(2.5)==2.0 and nb_trunc(-2.5)==-2.0
```

### 03. An `f32` constant or literal makes native arithmetic run in double

`(ONE + x) - ONE` with `const ONE: f32` or with `1.0` written inline is
computed in double in native code and in `f32` in the Pilot. Bind every `f32`
constant or literal to a local first; an untyped `let one=FC_ONE` also works.

```
// Bind each f32 constant or literal to a typed local before arithmetic.
const FC_ONE: f32=1.0
fn fc_round(x: f32) -> u32:
	let one: f32=FC_ONE
	return f32_to_bits((one+x)-one)
fn fc_scale(x: f32) -> u32:
	let three: f32=3.0
	return f32_to_bits((x*three)/three)
pub fn test_fc_round() -> bool:
	return fc_round(f32_from_bits(0x33800000))==0
pub fn test_fc_scale() -> bool:
	return fc_scale(f32_from_bits(0x3f800001))==0x3f800001
```

Cost: one binding per constant per function.

### 04. A local array larger than the wasm stack is accepted

The wasm stack is 64 KiB unless the linker is told otherwise. A frame that does
not fit either traps (`memory access out of bounds`) or, with a linker that
places static data below the stack, overwrites that data and returns status 0.
Pass the stack size as two separate arguments; the `=` form is dropped without
a message (30):

    laser build app.lsrk --target=wasm32 --release --lean -o app.wasm \
      --wasm-ld-arg -z --wasm-ld-arg stack-size=1048576

Keep buffers above a few kilobytes out of locals: have the caller lend them
(see 09).

### 05. `Slice[i64]` is emitted as a byte slice; an exported `edit Arena[T]` gets a wrong Rust binding

Hold signed keys as `u64` bit patterns in a `Slice[u64]` and convert at each
use. `FixedArray[i64, N]` indexed directly and `Arena[i64]` are correct; only
the slice is wrong. Do not export a function with an `Arena` parameter: keep
arenas inside K and export scalars and slices.

```
// Signed keys held as u64 bit patterns in a Slice[u64].
fn sk_key(bits: u64) -> i64:
	return as_i64(bits)
fn sk_bits(key: i64) -> u64:
	return as_u64(key)
fn sk_lower_bound(keys: Slice[u64], want: i64) -> u32:
	facets fuel
	var lo: u32=0
	var hi=keys.len
	while lo<hi:
		let mid=lo+((hi-lo)/2)
		if sk_key(keys[mid])<want: lo=mid+1
		else: hi=mid
	return lo
pub fn test_sk_roundtrip() -> bool:
	return sk_key(sk_bits(-5))==-5
pub fn test_sk_search() -> bool:
	var a: FixedArray[u64, 4]=fixed_new()
	a[0]=sk_bits(-9)
	a[1]=sk_bits(-2)
	a[2]=sk_bits(3)
	a[3]=sk_bits(40)
	return sk_lower_bound(keys: a.as_slice(), want: 3)==2
```

Cost: `as_i64` at every comparison.

### 06. The byte budget of `arena_new(n)` differs between the Pilot and native code

For a budget of 8 bytes native code accepts 1024 one-byte pushes and the Pilot
8; for 1500 native accepts 1024 and the Pilot 1500. Use `arena_new(0)` and
enforce the limit yourself. Native only.

```
fn bd_push(edit a: Arena[u8], limit: u32, b: u8) -> bool:
	if a.len>=limit: return false
	return a.push(b)
fn bd_count(limit: u32) -> u32:
	facets no_gc, fuel
	var data: Arena[u8]=arena_new(0)
	var n: u32=0
	for i in 0..<100000:
		if not bd_push(edit a: data, limit:, b: 0): return n
		n=n+1
	return n
pub fn test_bd_8() -> bool:
	return bd_count(8)==8
pub fn test_bd_1500() -> bool:
	return bd_count(1500)==1500
pub fn test_bd_5000() -> bool:
	return bd_count(5000)==5000
```

### 07. Duplicate names are not reported; a duplicate constant silently wins

After joining files, two `const` with one name compile and every use gets the
later value. Two functions with one name pass `laser check` and fail in clang
(or blame a call for its argument count). Prefix every top-level name with the
file's own prefix and scan the joined file before building:

    grep -hoE '^(pub )?(fn|const|record|sum|owner) +[A-Za-z_][A-Za-z_0-9]*' joined.lsrk \
      | awk '{print $NF}' | sort | uniq -d

Any line it prints is a duplicate.

### 08. A record field or sum variant named with a Beam keyword hangs the compiler

`out: u32` as a record field sends `laser check` into unbounded memory growth
(more than a gigabyte a second) with no message. Names seen to do this: `out`,
`in`, `inout`, `var`, `let`, `fn`, `type`, `const`, `extern`, `use`, `pub`,
`true`, `false`, `move`, `project`, `with`, `give`, `for`, `while`, `if`,
`else`, `match`, `return`, `fail`, `try`, `tailcall`, `break`, `continue`,
`comptime`. C keywords (`default`, `short`, `signed`, `case`, `int`, `float`,
`register`, ...) pass `laser check` and fail in clang (29). Add a suffix:

```
// Suffix a field whose Rust name is a C or Beam keyword.
record KwVocab:
	default_: u32
	out_: u32
pub fn test_kw_fields() -> bool:
	let v=KwVocab(default_: 1, out_: 2)
	return v.default_+v.out_==3
```

Run the compiler under a memory limit when a check does not return at once.

## Limits with an error message, most reported first

### 10. A program of several files cannot be built with `--target`, and records do not cross files

`--target=wasm32` and `--target=native64` refuse any file with an import. At
af0e038d no record can be imported; at dc92ac9b a `pub record` whose fields are
all fixed-width integers can, but a function that takes or returns a record
still cannot be imported, and a record with an `f32`, `f64`, `bool` or record
field cannot be shared. Keep one file of shared declarations and join the
sources in a fixed order into one file, then check, test and build that file.
Declare the shared records without `pub` (af0e038d refuses `pub record`):

    grep -hv '^from ' types.lsrk provider.lsrk app.lsrk > joined.lsrk
    laser test joined.lsrk
    laser build joined.lsrk --target=wasm32 --release --lean -o app.wasm

Use one indentation style in every file (a file that mixes tabs and two-space
levels is refused), give every top-level name a per-file prefix, and run the
duplicate scan of 07 on the result. A file that holds only declarations cannot
be checked alone at either commit.

To use a `std` function from K, lower the K file to Beam and join the `std`
source in front of it:

    laser lower-k digest.lsrk > lowered.lsr
    (grep -v '^use ' "$STD/sha256.lsr"; cat lowered.lsr) > digest_joined.lsr
    laser test digest_joined.lsr
    laser build digest_joined.lsr --target=wasm32 --release --lean -o digest.wasm

```
// sha256_digest comes from std/sha256.lsr, joined in by the commands above.
pub fn hs_first(msg: Slice[u8]) -> u8:
	let d: FixedArray[u8, 32]=sha256_digest(msg)
	return d[0]
pub fn test_hs_first() -> bool:
	return hs_first(b"abc")==186
```

`laser check digest.lsrk` alone passes with `sha256_digest` unresolved (02), so
test only the joined file. Cost: diagnostics carry line numbers of the joined
file, and every name shares one namespace.

### 11. The Lean build gate rejects a `for` whose end is not a plain local

`laser check` and `laser test` pass; `laser build --lean` says only
`function N failed Lean cutpoint check` for the function and for every caller.
`laser verify file.lsrk --lean` prints the function names. Forms seen to fail
as a range end: a record field (`r.n`), a call, a cast (`as_u32(n)`), a
quotient (`s.len/8`), a wrapping difference (`hi-%lo`), a `var` assigned inside
the loop; also `a.at(a.len-1)` inside a `while`. Forms that pass: a parameter,
a `let`, `s.len`, `a.len`. Bind the end (or the index) to a `let` on the line
before:

```
// laser build 11-lean-loop-bound-local.lsrk --release --lean --emit-abi $OUT -> builds. Each range end of 11-lean-loop-bound.lsrk is bound to a local before its loop.
record LbCount:
	n: u32
fn lb_len(n: u32) -> u32:
	return n
@export_abi
pub fn lb_field(r: LbCount) -> u32:
	facets fuel
	let end=r.n
	var x: u32=0
	for i in 0..<end:
		x=x+%1
	return x
@export_abi
pub fn lb_call(n: u32) -> u32:
	facets fuel
	let end=lb_len(n)
	var x: u32=0
	for i in 0..<end:
		x=x+%1
	return x
@export_abi
pub fn lb_cast(n: u64) -> u32:
	facets fuel
	let end=as_u32(n)
	var x: u32=0
	for i in 0..<end:
		x=x+%1
	return x
@export_abi
pub fn lb_quotient(s: Slice[u8]) -> u32:
	facets fuel
	let end=s.len/8
	var x: u32=0
	for i in 0..<end:
		x=x+%1
	return x
@export_abi
pub fn lb_difference(lo, hi: u32) -> u32:
	facets fuel
	let end=hi-%lo
	var x: u32=0
	for i in 0..<end:
		x=x+%1
	return x
@export_abi
pub fn lb_caller(n: u32) -> u32:
	return lb_field(LbCount(n:))
pub fn test_lb_all() -> bool:
	return lb_caller(3)==3 and lb_call(3)==3 and lb_cast(3)==3 and lb_difference(lo: 1, hi: 4)==3
```

If a function still fails after that, `laser verify --lean` lists the facts it
could not prove (for example an unguarded `count+1`); guard them or split the
function until the failing loop is alone.

### 09. `Arena` and `Pool` do not exist on wasm32

`laser check --target=wasm32` passes and the build fails in clang
(`'LaserArena' undeclared`). For code that must build for both targets, take
storage from the caller as an `edit` slice and return how much was used:

```
// Storage the caller lends, filled up to its capacity. Builds for native and
// wasm32. The count returned tells the caller whether everything fit, so it
// can retry with a larger store.
@export_abi
pub fn st_collect(edit store: Slice[u8], src: Slice[u8]) -> u32:
	facets no_gc, fuel
	var n: u32=0
	for i in 0..<src.len:
		if n>=store.len: break
		store[n]=src[i]
		n=n+1
	return n

fn st_sum(d: Slice[u8]) -> u32:
	facets fuel
	var t: u32=0
	for i in 0..<d.len: t=t+as_u32(d[i])
	return t

pub fn test_st_collect() -> bool:
	var buf: FixedArray[u8, 8]=fixed_new()
	let n=st_collect(edit store: buf.as_mut_slice(), src: b"abc")
	if n!=3: return false
	let all=buf.as_slice()
	let got=all.take(n)
	return st_sum(got)==294
pub fn test_st_full() -> bool:
	var buf: FixedArray[u8, 2]=fixed_new()
	return st_collect(edit store: buf.as_mut_slice(), src: b"abc")==2
```

Cost: every growable Rust container becomes a capacity the caller chooses, and
a refusal path when it is too small.

### 12. An `Arena` cannot be viewed as a slice

`a.as_slice()` and every similar spelling is an unknown method. Index the arena
directly, or copy the range into a fixed buffer and slice that. Native only.

```
// Native only. Read an Arena by index, or copy a range out and slice the copy.
fn al_sum(a: Arena[u8]) -> u32:
	facets fuel
	var t: u32=0
	for i in 0..<a.len: t=t+as_u32(a[i])
	return t
fn al_copy(a: Arena[u8], edit dst: Slice[u8]) -> u32:
	facets fuel
	var n=a.len
	if dst.len<n: n=dst.len
	for i in 0..<n: dst[i]=a[i]
	return n
fn al_first(d: Slice[u8]) -> u8:
	if d.len==0: return 0
	return d[0]

pub fn test_al_index() -> bool:
	var a: Arena[u8]=arena_new(0)
	if not a.push(1): return false
	if not a.push(2): return false
	return al_sum(a)==3
pub fn test_al_copy() -> bool:
	var a: Arena[u8]=arena_new(0)
	if not a.push(9): return false
	var buf: FixedArray[u8, 4]=fixed_new()
	let n=al_copy(a:, edit dst: buf.as_mut_slice())
	return n==1 and al_first(buf.as_slice())==9
```

Cost: slice helpers need a second, arena-indexed copy, or a copy of the bytes.

### 13. Pilot tests: 5,000,000 steps a test, and every slice argument is copied on every call

A test over the limit fails with `pilot=Err("Trap(FuelExhausted)")` while both
native arms pass; there is no option to raise it. Split long replays into
several `test_*` functions that each restart from a recorded state. A helper
called in a loop with a large slice makes the Pilot copy the slice each time
(2048 calls on a 2 MiB array take about 20 s; the same reads written as `h[i]`
in the loop body take under a second): in tests, index the array in the loop
body or keep the test's arrays small, and run full-size vectors through the
native ABI. A failing test is named in the plain output of `laser test`,
not in `--json` (43).

### 19. A checked `u64` product does not link on wasm32 (`__multi3`)

`a*b` on `u64` fails at link time, and so does the usual guard
`if a>MAX/b: ...` followed by `a*%b`, because the optimizer turns the guard
back into a wide multiply. Multiply 32-bit halves with `*%`:

```
record MuProduct:
	ok: bool
	value: u64
fn mu_product(a, b: u64) -> MuProduct:
	let ah=a>>32
	let al=a&4294967295
	let bh=b>>32
	let bl=b&4294967295
	if ah!=0 and bh!=0: return MuProduct(ok: false, value: 0)
	let cross=(ah*%bl)+%(al*%bh)
	if cross>4294967295: return MuProduct(ok: false, value: 0)
	let high=cross<<32
	let sum=high+%(al*%bl)
	if sum<high: return MuProduct(ok: false, value: 0)
	return MuProduct(ok: true, value: sum)
@export_abi
pub fn mu_fits(a, b: u64) -> bool:
	let p=mu_product(a:, b:)
	return p.ok
@export_abi
pub fn mu_value(a, b: u64) -> u64:
	let p=mu_product(a:, b:)
	return p.value
pub fn test_mu_fits() -> bool:
	let p=mu_product(a: 4294967296, b: 4294967295)
	let q=mu_product(a: 18446744073709551615, b: 1)
	let r=mu_product(a: 6700417, b: 2753074036095)
	return p.ok and p.value==18446744069414584320 and q.ok and q.value==18446744073709551615 and r.ok and r.value==18446744073709551615
pub fn test_mu_refuses() -> bool:
	let p=mu_product(a: 4294967296, b: 4294967296)
	let q=mu_product(a: 18446744073709551615, b: 2)
	let r=mu_product(a: 6700417, b: 2753074036096)
	return not p.ok and not q.ok and not r.ok
```

When both operands are known to fit in 32 bits, widen them and use `*%`
directly.

### 18. No arrays of records, no array inside a record or owner, `FixedArray` up to 1,048,576 elements

Keep the array beside the record and pass both. A slice of records must be an
`edit` parameter and its record may hold only fixed-width numbers; otherwise
store rows as numbers at a fixed stride in a `Slice[u32]` or `Slice[f32]`.
Buffers above 1,048,576 elements have to come from the caller.

```
// A record cannot hold a FixedArray. Keep the array beside the record and
// pass both; the record carries only the count.
record AfQueue:
	count: u32
fn af_add(edit q: AfQueue, edit buf: FixedArray[u8, 16], x: u8) -> bool:
	let at=q.count
	if at>=16: return false
	buf[at]=x
	q.count=at+1
	return true

pub fn test_af_add() -> bool:
	var buf: FixedArray[u8, 16]=fixed_new()
	var q=AfQueue(count: 0)
	if not af_add(edit q:, edit buf:, x: 7): return false
	return q.count==1 and buf[0]==7
```

### 14. A sum variant cannot carry a payload in K

Use a fieldless sum as the tag and a record beside it, built only through
constructor functions.

```
// A fieldless tag beside its payload. Only the constructors build the record,
// so a reader may trust raw exactly when kind is Definite.
sum SpKind:
	Definite
	MinContent
	MaxContent
record SpAvailable:
	kind: SpKind
	raw: i32
fn sp_definite(raw: i32) -> SpAvailable:
	return SpAvailable(kind: SpKind.Definite, raw:)
fn sp_min_content() -> SpAvailable:
	return SpAvailable(kind: SpKind.MinContent, raw: 0)
fn sp_or(a: SpAvailable, fallback: i32) -> i32:
	match a.kind:
		SpKind.Definite: return a.raw
		SpKind.MinContent: return fallback
		SpKind.MaxContent: return fallback

pub fn test_sp_definite() -> bool:
	return sp_or(a: sp_definite(7), fallback: -1)==7
pub fn test_sp_min() -> bool:
	return sp_or(a: sp_min_content(), fallback: -1)==-1
```

Cost: the compiler no longer stops a reader from using the payload of the
wrong variant.

### 15, 16. No function-typed parameters, traits or generics

Name the closed set of operations with a sum and dispatch on it. For an open
set supplied by the host, use the request form of 17.

```
// A closed set of operations named by a tag stands in for a function value
// or a trait object. Adding an operation means adding a variant and an arm.
sum CbOp:
	Double
	Square
fn cb_apply(op: CbOp, x: u32) -> u32:
	match op:
		CbOp.Double: return x*2
		CbOp.Square: return x*x
fn cb_map(op: CbOp, edit xs: Slice[u32]) -> u32:
	facets fuel
	for i in 0..<xs.len: xs[i]=cb_apply(op:, x: xs[i])
	return xs.len

pub fn test_cb_map() -> bool:
	var a: FixedArray[u32, 2]=fixed_new()
	a[0]=3
	a[1]=4
	let n=cb_map(op: CbOp.Square, edit xs: a.as_mut_slice())
	return n==2 and a[0]==9 and a[1]==16
```

Cost: each generic Rust function is written once per element type.

### 17. K cannot call a host function

There is no `extern` declaration in K. Split the work at each host effect: K
returns a request code, the host performs it and calls K again with the result.

```
// K decides and the host performs. The host driver calls hc_request, does the
// one effect asked for, then calls hc_advance with the effect's result.
// States: 0 start, 1 opened, 2 closed, 3 open failed.
const HC_DONE: u32=0
const HC_OPEN: u32=1
const HC_CLOSE: u32=2
@export_abi
pub fn hc_request(state: u32) -> u32:
	if state==0: return HC_OPEN
	if state==1: return HC_CLOSE
	return HC_DONE
@export_abi
pub fn hc_advance(state: u32, result: i32) -> u32:
	if state==0 and result>=0: return 1
	if state==0: return 3
	if state==1: return 2
	return state

pub fn test_hc_opens_then_closes() -> bool:
	let opened=hc_advance(state: 0, result: 5)
	if hc_request(opened)!=HC_CLOSE: return false
	let closed=hc_advance(state: opened, result: 0)
	return hc_request(closed)==HC_DONE
pub fn test_hc_open_failure_stops() -> bool:
	let failed=hc_advance(state: 0, result: -2)
	return failed==3 and hc_request(failed)==HC_DONE
```

Cost: one state per suspension point, and the host owns every loop over
effects.

### 20 to 23, 28, 31, 35. Small statement forms

A call statement must bind its result (`let _=f(...)`); `match` takes sum
variants only, so match integers with `if`; assign a nested field by copying
the inner record out and back; bind a shift count to a typed local when the
shifted value and the count differ in width; write `edit` and the type on each
editable parameter; write `1.0e-9`, not `1e-9`; use `or`, not `|`, on bools
(the Pilot rejects `|`).

```
record SfInner:
	x: u32
record SfOuter:
	inner: SfInner
	n: u32
fn sf_mark(edit s: Slice[u8]) -> bool:
	if s.len>0: s[0]=1
	return true
fn sf_fill(edit a: Slice[u8], edit b: Slice[u8]) -> bool:
	if a.len==0 or b.len==0: return false
	a[0]=1
	b[0]=2
	return true
pub fn sf_name(k: u32) -> u32:
	if k==0: return 10
	if k==1: return 20
	return 0
pub fn sf_byte(v: u64, i: u32) -> u64:
	let count: u32=8*i
	return v>>count
pub fn test_sf_call() -> bool:
	var a: FixedArray[u8, 4]=fixed_new()
	let _=sf_mark(edit s: a.as_mut_slice())
	return a[0]==1
pub fn test_sf_match() -> bool:
	return sf_name(1)==20 and sf_name(7)==0
pub fn test_sf_nested() -> bool:
	var o=SfOuter(inner: SfInner(x: 1), n: 2)
	var inner=o.inner
	inner.x=5
	o.inner=inner
	return o.inner.x==5 and o.n==2
pub fn test_sf_shift() -> bool:
	return sf_byte(v: 65280, i: 1)==255
pub fn test_sf_edit() -> bool:
	var x: FixedArray[u8, 4]=fixed_new()
	var y: FixedArray[u8, 4]=fixed_new()
	let ok=sf_fill(edit a: x.as_mut_slice(), edit b: y.as_mut_slice())
	return ok and x[0]==1 and y[0]==2
pub fn test_sf_literal() -> bool:
	let tiny: f64=1.0e-9
	return tiny<1.0 and tiny>0.0
pub fn test_sf_or() -> bool:
	let a=false
	let b=true
	return a or b
```

### 24. `f64_fmod` is missing on wasm32

`f64_fmod` passes natively and fails to compile for wasm32. This exact
remainder uses no runtime function:

```
// Exact f64 remainder with the sign of x, by shift and subtract on the bit
// patterns. Uses no runtime function, so it builds for wasm32.
@export_abi
pub fn fm_rem(x, y: f64) -> f64:
	facets fuel
	var ux=f64_to_bits(x)
	var uy=f64_to_bits(y)
	var ex=as_i32((ux>>52)&0x7ff)
	var ey=as_i32((uy>>52)&0x7ff)
	let sign=ux&0x8000000000000000
	// y is zero or NaN, or x is infinite or NaN.
	if (uy<<1)==0 or (uy<<1)>0xffe0000000000000 or ex==0x7ff: return f64_from_bits(0x7ff8000000000000)
	if (ux<<1)<=(uy<<1):
		if (ux<<1)==(uy<<1): return f64_from_bits(sign)
		return x
	if ex==0:
		var i=ux<<12
		while (i>>63)==0:
			ex=ex-1
			i=i<<1
		ux=ux<<as_u64(1-ex)
	else:
		ux=(ux&0x000fffffffffffff)|0x0010000000000000
	if ey==0:
		var j=uy<<12
		while (j>>63)==0:
			ey=ey-1
			j=j<<1
		uy=uy<<as_u64(1-ey)
	else:
		uy=(uy&0x000fffffffffffff)|0x0010000000000000
	while ex>ey:
		let d=ux-%uy
		if (d>>63)==0:
			if d==0: return f64_from_bits(sign)
			ux=d
		ux=ux<<1
		ex=ex-1
	let last=ux-%uy
	if (last>>63)==0:
		if last==0: return f64_from_bits(sign)
		ux=last
	while (ux>>52)==0:
		ux=ux<<1
		ex=ex-1
	if ex>0: ux=(ux-%0x0010000000000000)|(as_u64(ex)<<52)
	else: ux=ux>>as_u64(1-ex)
	return f64_from_bits(ux|sign)

pub fn test_fm_hue() -> bool:
	return fm_rem(x: 725.0, y: 360.0)==5.0 and fm_rem(x: -725.5, y: 360.0)==-5.5
pub fn test_fm_signs() -> bool:
	return fm_rem(x: 7.5, y: -2.0)==1.5 and f64_to_bits(fm_rem(x: -720.0, y: 360.0))==0x8000000000000000
pub fn test_fm_nan() -> bool:
	let r=fm_rem(x: 1.0, y: 0.0)
	return r!=r
```

### 26. Recursion fails the Lean build gate

`laser test` passes; `laser build --lean` fails. Use an explicit stack.

```
// Recursion over a tree becomes a loop over an explicit stack of node ids.
// left[i] and right[i] name node i's children, RC_NONE for no child.
// Returns the node count, or RC_NONE when the tree is deeper than the stack.
const RC_NONE: u32=0xffffffff
fn rc_count(left, right: Slice[u32], root: u32) -> u32:
	facets fuel
	var stack: FixedArray[u32, 64]=fixed_new()
	var top: u32=1
	var seen: u32=0
	stack[0]=root
	while top>0 and seen<left.len:
		top=top-1
		let at=stack[top]
		seen=seen+1
		if at<left.len and at<right.len:
			let l=left[at]
			let r=right[at]
			if l!=RC_NONE:
				if top>=64: return RC_NONE
				stack[top]=l
				top=top+1
			if r!=RC_NONE:
				if top>=64: return RC_NONE
				stack[top]=r
				top=top+1
	return seen

pub fn test_rc_count() -> bool:
	var l: FixedArray[u32, 4]=fixed_new()
	var r: FixedArray[u32, 4]=fixed_new()
	for i in 0..<4:
		l[i]=RC_NONE
		r[i]=RC_NONE
	l[0]=1
	r[0]=2
	l[2]=3
	return rc_count(left: l.as_slice(), right: r.as_slice(), root: 0)==4
```

### 25. Owners: no `--target`, and only scalars cross the boundary

`--owner Name` cannot be combined with `--target`; build owners with the native
default and build the portable functions separately. An owner method cannot
return a record: return scalars, one accessor per field. The file name of an
owner build must be a valid identifier.

### 36, 39. Loans

A view made in a `let` (`let same=a.as_slice().eq_at(...)`) keeps the array
locked to the end of the block; make the view in a helper's argument instead.
A call cannot read a field of a value it also passes as `edit`; read the field
into a local first. The hints printed with LSR1003 are written in Beam syntax.

```
record LoCur:
	pos: u32
fn lo_step(edit c: LoCur, by: u32) -> bool:
	c.pos=c.pos+%by
	return true
fn lo_starts(s: Slice[u8]) -> bool:
	if s.len<2: return false
	return s.eq_at(0, b"ab")
pub fn test_lo_view() -> bool:
	var a: FixedArray[u8, 4]=fixed_new()
	let same=lo_starts(a.as_slice())
	a[0]=1
	return not same and a[0]==1
pub fn test_lo_read_first() -> bool:
	var c=LoCur(pos: 1)
	let by=c.pos
	let ok=lo_step(edit c:, by:)
	return ok and c.pos==2
```

### 37. A record cannot store a slice

Store offsets and pass the bytes beside the record.

```
// Keep offsets in the record and pass the bytes beside it.
record SvRun:
	start: u32
	len: u32
fn sv_first(text: Slice[u8], run: SvRun) -> u8:
	if run.start>text.len: return 0
	let rest=text.tail(run.start)
	if run.len==0 or run.len>rest.len: return 0
	return rest[0]

pub fn test_sv_first() -> bool:
	return sv_first(text: b"hello world", run: SvRun(start: 6, len: 5))==119
pub fn test_sv_outside() -> bool:
	return sv_first(text: b"hello", run: SvRun(start: 9, len: 1))==0
```

### 38. No panic or unwinding

Return the refusal as data.

```
// A refusal is an ordinary result: a status beside the value.
record RfTaken:
	ok: bool
	code: u32
	value: u32
fn rf_take(have, want: u32) -> RfTaken:
	if want>have: return RfTaken(ok: false, code: 1, value: 0)
	return RfTaken(ok: true, code: 0, value: have-want)

pub fn test_rf_refuses() -> bool:
	let r=rf_take(have: 2, want: 5)
	return not r.ok and r.code==1
pub fn test_rf_takes() -> bool:
	let r=rf_take(have: 5, want: 2)
	return r.ok and r.value==3
```

### 40. Argument order and indentation

Labelled constructor and call arguments must be in declaration order. A single
argument needs no label; from two up every argument is labelled, and
`f(edit s:, n:)` puns a variable of the same name. One file uses either tabs or
two spaces, never both.

### 29, 33, 34. Names and operators that reach the C compiler

Do not name a field or parameter with a C keyword (see 08). Name files with
letters, digits and underscores, starting with a letter: a hyphen or a leading
digit breaks byte-string constants in clang and is refused by `--owner` and
`--check-asm` builds. `a==b` on two slices fails in clang: compare with the
loop of 01.

### 32. After changing a function between private and exported, clear the cache

The second build reports `CAS HIT` and the archive lacks the exported symbol,
so the link fails with an undefined `laser_<name>`. Use a new `LASER_CACHE_DIR`
(or delete it) after such an edit.

### 41. `--static-lib` needs LLVM's `ar`

The build runs `ar rcsD`, which the macOS system `ar` rejects. Put LLVM's `ar`
first on `PATH`, or compile the emitted C with clang and archive it yourself.
