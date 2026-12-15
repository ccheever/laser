# Contract types

## Friction

Compiler dc92ac9b imports integer layouts only. This works for CtTy
projections. Native scalar and slice calls can import individual rows.
Shared arena calls still need a join. Reproducer and evidence follow.

### Layout imports

Rust Frame::find and Scope::lookup share a Frame. The equivalent small
case below runs with laser check app.lsrk.

```
 // pair.lsrk
pub record Pair:
	n: u32
 // count.lsrk
from "pair.lsrk" import Pair
pub fn count(p: Pair) -> u32:
	return p.n
 // app.lsrk
from "pair.lsrk" import Pair
from "count.lsrk" import count
pub fn run(n: u32) -> u32:
	return count(Pair(n: n))
```

```
app.lsrk:   [LSR0203] Error line 2:1 (29..59): public symbol count.count cannot be imported into K because argument 1 is neither a scalar nor a slice
    hint: Keep the call in its defining module or expose a scalar result with scalar or slice arguments.
```

I want a call with an explicitly imported nominal record. I used
scalar/slice entry points and local projections. Join the owner and
helpers for arena or record signatures.

### Loop bounds and imported certificates

Copying a folded URL error in src/url.rs needs the payload length.
`laser verify len.lsrk --lean` on this reduction fails.

```
record Local:
	n: u32

pub fn run(n: u32) -> u32:
	facets no_gc, fuel
	let p=Local(n:)
	var seen: u32=0
	for i in 0..<p.n:
		seen+=1
	return seen
```

```
len.run (function 0), declared on K line 4: Lean cutpoint check failed. Function not proved.
[LEAN_CUTPOINT_FAIL] run (line 4:1 (23..49)) [fn_cutpoint]: Lean Checker rejected function `run` cutpoints or acyclicity check (entire function mask revoked fail-closed)
```

I wanted `0..<result.length`. I used `let n=result.length` followed by
`0..<n`. The compiler suggested this change. The proof then succeeds.
The initial import of base_validate also refused a no_alloc claim
with `K_ALLOC_IMPORT`, `the imported interface lacks a checked no_alloc bound`.
The provider has no such claim. I kept portable Lean verification and
checked allocation separately. No compiler changes requested for this.

### Missing import reaches execution

The src/frame.rs retry test called ct_frame_push_name in a consumer
that imported ct_frame_new from the same provider. K accepted it without
an explicit import. Here is the reduction at dc92ac9b.

```
// api.lsrk
pub fn visible(n: u32) -> u32:
	return n

pub fn missing(n: u32) -> u32:
	return n+1
// use_api.lsrk
from "api.lsrk" import visible
pub fn test_call() -> bool:
	return missing(visible(2))==3
```

`laser test use_api.lsrk` printed

```
  FAIL test_call: pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") arm1=`test_call 0 0` arm2=`test_call 0 0`
3-arm parity test use_api.lsrk: 0/1 passed (Native -O3 == ASan/UBSan == Pilot) in 844.72 ms
```

I added explicit named imports for prepare and push_name. The frame
case then passed 1/1 on three arms. I want an unbound-call diagnostic
before native lowering.

### Allocation claim across a text import

A reduced version of URL input validation uses text.lsrk from base
snapshot 002. Run `laser verify claim.lsrk --lean`.

```
from "text.lsrk" import base_validate
pub fn check_text(s: Slice[u8]) -> u64:
	facets no_gc, fuel
	certify no_alloc
	return base_validate(s)
```

```
  K_ALLOC_IMPORT  check_text → text.base_validate  (claim line 5:2 (117..140))
  the imported interface lacks a checked no_alloc bound
  check the provider and its exported contract
  claim.check_text (function 0), declared on K line 2: failed certify no_alloc (includes callees)
```

A provider with a checked bound would allow this client claim.
The port leaves the provider unchanged and makes no transitive
no_alloc claim. The test runner keeps Lean verification enabled.

### Growth syntax

The index in src/frame.rs grows to accommodate later bindings.
The reduced case asks for the usual assignment form.

```
pub fn grow(n: u32) -> u32:
	var cap: u32=n
	cap*=2
	return cap
```

```
multiply.lsrk: K line 3: invalid assignment target
```

The port uses `cap=cap*2` with a checked upper limit before doubling.

## Group integration

The lead owns url, frame and frames. PLAN.md assigns the remaining
64 rows to 13 separate writers. The latest local merge at 4c2a6677
includes no other contract/types group outputs. Assembly requires
the following interfaces.

| Group | Files | Lines | Missing for assembly |
|---|---:|---:|---|
| algebra | 7 | 1,937 | ct_ty_put, unification, roster, IDs, depth and list bounds |
| records | 7 | 1,238 | field indexes, record update checks, placeholder values and sink |
| events | 11 | 1,781 | handler metadata, resource pages and event shape declarations |
| routes | 3 | 1,760 | route checks and path and query expansion |
| collections | 4 | 2,094 | declaration and binding maps, ordered site checks and origin suites |
| data | 1 | 1,446 | literal reader, schema validation and canonical values |
| checks | 8 | 2,220 | directional compatibility, cycles, commands, view rules and maximum tests |
| calls | 5 | 1,966 | calls, actions, sends, tasks and sequence gates |
| patterns | 6 | 2,072 | match arms, each, inject, property, persistence and ownership passes |
| components | 4 | 2,926 | component settlement, derive and closed-interface selection |
| facts | 3 | 2,077 | interval, sequence and refinement propagation |
| holes | 2 | 2,466 | rankings, diagnostics and vNext passes |
| driver | 3 | 2,343 | check generation, work stack, syntax bridge and final scope and page suites |

The syntax provider exposes the schema and lexer. Tree, walks, expansion
and hygiene are still absent. The plan provider's values group reports
partial support for value.rs and shared.rs. These gaps block full
assembly. The three lead files have no calls to those APIs. Other
writers can develop against the frozen record layouts.

## Adoption

The K adapter regressed on all three measured workloads. Relative
to shipping Rust, the combined benchmark reported +305.77% for URL
admission, +64.08% for warmed frame lookup and +21.41% for a checker
invocation. Requested bytes per check rose by 36,824. Keep Rust.
The lane brief excludes reviewers. The coordinator owns rung 4.
