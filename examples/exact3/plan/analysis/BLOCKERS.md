# Plan analysis

## Current status

No source lines are blocked. The authority methods now execute Laser
Wasm during both Rust const evaluation and ordinary runtime calls.
The small interpreter accepts only the straight-line i32 instructions
needed by the two exports. A future change in compiler output may require
adding support for more Wasm instructions. The check compares it against
Node and refuses unrecognized instructions.

## Friction

Rust 1.100.1 rejected a direct call to the native K export from a
const function with E0015. The alternative const_eval_select intrinsic
was unstable (E0658). A const-compatible scalar binding emitted by Laser
would remove the need for the Wasm interpreter in oracle/const_wasm.rs.
This is a binding cost. All authority decisions remain in K.

These are historical observations from bringing up the port. Update 3
supports multi-file Wasm and cross-module record arguments. The existing
join still serves production and tests. Update 4 also supports arenas on Wasm.

An inline byte table indexed as `b"abc"[i]` in a private test gave
`index a named slice`. I used `let jumps=b"abc"` and `jumps[i]`. I
would like both forms to lower to the same checked access.

The workspace uses Rust 1.100.1, the Laser directory uses Rust 1.93.1.
Using rustc from the latter to link the oracle gave E0514. The driver
uses RUSTUP_TOOLCHAIN and records the actual compiler version.

Update 6 supports nested public records. The mixed Plan module also
contains a PlanStatus sum which still requires the source join. I joined vendor/plan/types.lsrk before the consumers. I would
prefer to import PlanPage and PlanCode from the frozen mixed module.

Combining line parsing, updates and final publication in one loop with
local count, mask, forget and pos gave "device.function 30 failed Lean
cutpoint check". Replaced the loop body with pa_grant(edit g: PaGrants)
and kept checked arithmetic. I wanted the equivalent local bindings to
verify or a diagnostic identifying the back edge and inequality.

The minimal consumer `from "json.lsrk" import base_accept` followed by
`pub fn pa_ok(s: Slice[u8]) -> bool: return base_accept(s)` with the base
siblings builds natively. For delivery.rs production the Wasm build says
`--target requires a standalone K or Beam source file`. I joined the three
unchanged vendors in scratch, dropping only import directives. I would
prefer the same module graph on both targets.

For the upper-frame mask in row_deps.rs, the following minimal source
passed to laser verify with --lean produces two diagnostics.

```k
pub fn frames(depth: u32) -> u64:
	return as_u64(0xffffffffffffffff)<<(63-depth)
```

```text
[LSR0105] Error line 2:2 (35..80): integer literal 18446744073709551615 does not fit `u32`
[LSR0105] Error line 2:2 (35..80): binary operands have different integer types: `u64` and `u32`
```

In pa_out_of I check depth first, use a typed constant
`const PA_ALL_FRAMES: u64=0xffffffffffffffff` and bind
`let shift: u32=63-depth` before `PA_ALL_FRAMES<<shift`. I wanted the
literal to take the width of the explicit cast and the shift count to
take the type of depth.

The new Plan value decoder uses Arena. In lib.rs resource_placeholder
I need Value::from_bytes on native and Wasm. With
`laser build arena.lsrk --release --lean --target=wasm32 -o arena.wasm`,
this is enough to expose the limit.

```k
@export_abi
pub fn pa_one(x: u8) -> bool:
	facets no_gc, fuel
	var a: Arena[u8]=arena_new(0)
	return a.push(x)
```

```text
wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
```

I would like to use plan_values_roundtrip on both targets. For the
analysis boundary I used plan_reader_str, plan_reader_count and a
fixed stack of child counts in pa_value_bytes. K canonicalizes directly
into the caller's tentative output slice. No Rust parser fills this gap.

The historical K limitations above have local solutions or compiler fixes.
