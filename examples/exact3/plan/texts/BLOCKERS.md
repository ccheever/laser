# Plan texts limits

## Current status

No assigned source file is blocked. Compiler 378c10b8 fixed dynamic
needles, unknown calls, arena budgets, record-field loop ends, signed
slices and system archiving. The notes below retain the earlier failures
for comparison. The runner no longer substitutes llvm-ar. The explicit
diagnostic limit still checks rollback independently of arena size.

## Friction

The first native build of hour.lsrk failed with `ar: illegal option -- D`
and `ar rcsD failed (exit status: 1)`. Use the installed llvm-ar from
a scratch PATH. The first standalone Rust link failed with
`could not parse bitcode object file` (Rust LLVM 23 and Apple LLVM 21).
The Rust driver now uses rustc's own fat LTO.

## Dynamic needle silently treated as empty

strings.rs format_data compares an explicit cycle to "h12" and "h23".
The input "en H12" returned h23 on all three arms instead of None.
The C body had `_ndl_276[0] = {}` and called laser_bytes_eq_at with 0u.
Require dynamic slice equality or reject this call. Use base_compare on
a bounded slice. Reproducer and output follow.

```
fn plan_texts_probe(a, b: Slice[u8]) -> bool:
	return a.eq_at(0, b)

pub fn test_plan_needle() -> bool:
	return not plan_texts_probe(a: b"H12", b: b"h23")
  FAIL test_plan_needle: pilot=Ok(0) arm1=`test_plan_needle 0 0` arm2=`test_plan_needle 0 0`
3-arm parity test /Users/ccheever/k-port/lanes/plan-texts/scratch/needle.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 398.16 ms
```

## Friction continued

`for j in 0..<texts.len` with a PlanRange parameter failed Lean cutpoint
checking in plan_texts_check_table and every caller. Binding `let total=texts.len`
before the loop succeeded. I wanted the direct field loop. Separating
expression parsing also cleared a cutpoint rejection in plan_texts_piece.
An arena created inside the replay loop gave LSR1005 "cannot consume
outer moved value inside a while loop". I wanted a fresh job each time.
Creating it before the loop and clearing between calls worked.

## Surface record const boundary, worked around

plan/src/surface_arguments.rs defines generic const fn record_len and
record. The unchanged tests use them to size and initialize static
arrays. Even a scalar K variant fails direct constant evaluation.
See [repro/const.lsrk](repro/const.lsrk).

```
pub fn plan_record_len(n: u32) -> u32:
	return n+34

const PLAN_TEXTS_LEN: u32=plan_record_len(4)
```

`[LSR0114] Error line 4:1 (53..97): invalid constant PLAN_TEXTS_LEN. expression does not match the declared constant type`

Rust also rejects the generated runtime ABI before any link.

```
const LEN: u32 = match k::plan_texts_call(18, b"dice", &mut []) {
    Ok(n) => n, Err(_) => 0,
};
error[E0015]: cannot call non-const function `k::ffi::plan_texts_call` in constants
```

Rust also rejected the direct runtime/const dispatch probe with
`error[E0658]: use of unstable library feature core_intrinsics` and
`const_eval_select is not yet stable as a const intrinsic`.

The original obstacle covered the two constructors and copy helper,
30 of 294 lines (10.2%). It now holds back zero lines. requests.lsrk
supplies a scalar K state machine. Compile it for Wasm and interpret
those instructions in both const and dynamic Rust calls. The host only
projects fields and performs requested copies. A K span selects each
category word. There are no precomputed records or Rust constructor
bodies in the test overlay. A compiler-supplied const binding would
remove the need for our Wasm subset interpreter. The full native
library cannot be called directly in a Rust constant.

## Wasm arena

Building [repro/arena.lsrk](repro/arena.lsrk) with `--target=wasm32 --release --lean` gives

```
@export_abi
pub fn plan_texts_arena(v: u8) -> bool:
	var dst: Arena[u8]=arena_new(0)
	return dst.push(v)

wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
```

All three files need allocation for variable-size results. Use native
arena jobs and test the independent hour-cycle scanner and scalar
requests on Wasm. This limits Wasm coverage, not native file completion.

An inline conversion in `for j in 0..<as_u32(n)` failed Lean cutpoint
checks in plan_texts_bad_name. Writing `let digits=as_u32(n)` first
fixed it. Prefer supporting the direct expression.

### Reduced loop probes

```
record PlanRange:
	start: u32
	len: u32

fn plan_texts_count(texts: PlanRange) -> u32:
	var n: u32=0
	for i in 0..<texts.len:
		n+=1
	return n

cutpoint.plan_texts_count (function 0), declared on K line 5: Lean cutpoint check failed. Function not proved.
```

```
pub fn test_plan_drop() -> bool:
	var i: u32=0
	while i<2:
		var dst: Arena[u8]=arena_new(0)
		if not dst.push(99): return false
		i+=1
	return true

[LSR1005] Error line 3:2 (48..58): cannot consume outer moved value inside a `while` loop
```

## Friction after the merge

The initial diagnostic refusal test depended on a 1,024-byte arena.
On the earlier compiler the Pilot and native allocator disagreed at other limits. Use an
unbounded arena and roll back the attempted diagnostic when its final
length exceeds an explicit allowance. Prefer identical byte allowances
on every backend. Exercise 8, 1,024, 1,500 and both sides of exact fit.

The installed llvm-objdump crashed on a Wasm inspection probe with
`PLEASE submit a bug report` in getSymbolValue. The adapter reads
the Wasm sections itself. Unsupported instructions are build errors.

## For the lead

R6 assigns the three texts rows exclusively to texts/coverage.csv.
Please remove the duplicate plan/src/{strings,i18n,surface_arguments}.rs
rows from plan/coverage.csv. At integration d45a2a5d3 the aggregate
also counts each file one line high. The assigned table uses wc -l
(324, 673, 294). Only the lead can edit the aggregate.

The shared base 002 text module predates base_whitespace. A coordinated
snapshot upgrade can replace plan_texts_space. The full gate now
compares all Unicode scalars against the pinned Rust toolchain.

No shared record changes. The validation entry takes data, read-only
PlanTextsLocale and PlanTextsEntry arenas and two PlanTextsSlot projections.
Use PLAN_NONE for a missing slot and wire kind 2 for String. For a
BadReference the table is PLAN_NONE (header) or 44 (locales). Fields
1 through 5 denote header.locale, locales.name, header.format,
locales.format and locales.texts in order. Translate these local field
numbers to schema diagnostic names at the integration boundary.
The emitters use base snapshot 002 text and number. Join each once.
Place text before reader, and texts/requests.lsrk before texts/plural.lsrk
and texts/surface.lsrk. The native import consumer uses 24 of the 48
eligible declarations. Boolean and nested records, sums and functions
with record arguments still require the join.
