# Plan analysis

## Stable Rust const calls

Only delivery.rs is partial. BuildAuthority::development_linked and
BuildAuthority::is_development are const functions in Rust. K owns
both runtime results via pa_delivery operation 6. The default adapter
cannot also offer those signatures in const contexts. A minimal Rust
consumer of an external implementation shows the restriction.

```rust
unsafe extern "C" { fn pa_authority(v: u32) -> u32; }
pub const fn development_linked() -> bool { unsafe { pa_authority(1) != 0 } }
```

With rustc 1.100.1 and `--edition=2021 --crate-type=lib --emit=metadata`
this emits

```text
error[E0015]: cannot call non-const function `pa_authority` in constant functions
```

A separate experiment with
`core::intrinsics::const_eval_select` emitted E0658 and
`const_eval_select is not yet stable as a const intrinsic`.
This restriction is on the Rust side. No change to K lowering solves it.

The alternate pa_const_authority build makes the original const API
available via direct Rust tag construction and access. oracle/const.rs
compiles const declarations against both that build and stock Rust.
Development admission still runs in K. Combining const compatibility
and runtime K calls in one implementation would need stable selection
between const evaluation and runtime execution.

## Friction

These are historical observations from bringing up the port. Update 3
supports multi-file Wasm and cross-module record arguments. The existing
join still serves production and tests. Update 4 also supports arenas on Wasm.

An inline byte table indexed as `b"abc"[i]` in a private test gave
`index a named slice`. I used `let jumps=b"abc"` and `jumps[i]`. I
would like both forms to lower to the same checked access.

The workspace uses Rust 1.100.1, the Laser directory uses Rust 1.93.1.
Using rustc from the latter to link the oracle gave E0514. The driver
uses RUSTUP_TOOLCHAIN and records the actual compiler version.

Flat record imports cannot carry the existing PlanStatus sum or nested
Plan rows. I joined vendor/plan/types.lsrk before the consumers. I would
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
