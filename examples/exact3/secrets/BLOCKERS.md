# Secrets
## Friction
The native bindings are edition-sensitive and Cargo stores dependencies
in individual output directories. A direct rustc harness failed with
E0514 and E0463. Used a Cargo package and generated bindings instead.
Clang's versioned wasm-ld lookup required a scratch link to rust-lld.

### Arena budget in MemoryBackend::write_record

`$LASER test oracle/limit.lsrk` on af0e038d. Minimal input follows.

```
pub fn test_sec_limit() -> bool:
	facets no_gc, fuel
	var data: Arena[u8]=arena_new(8)
	for i in 0..<8:
		if not data.push(0): return false
	return not data.push(0)
```

```
FAIL test_sec_limit: pilot=Ok(1) arm1=`test_sec_limit 0 0` arm2=`test_sec_limit 0 0`
```

The generated native push uses 1024 inline bytes before enforcing growth
budget. Wanted refusal before any over-budget push. Keep the repro as
an expected disagreement. Production uses unbounded arenas. Also check
rollback across a real 1024-byte spill on all three arms.

### Wasm for Records

MemoryBackend::values and OAuthMemoryStore::credentials need persistent
containers. Building the arena replay with --target=wasm32 gives
`<stdin>:1348:34: error: unknown type name 'LaserArena'`.
Wanted hosted arenas on wasm32. Keep the hosted native owner and build
the portable functions separately. No Rust collection substitutes.

### Lean feedback

The natural `for i in 0..<row.key:` in sec_compare produced
`records.sec_compare (function 0): Lean cutpoint check failed. Function not proved.`
and five caller diagnostics. Wrote `let limit=row.key` then
`for i in 0..<limit:`. Also split reserve, shift and publish when
the larger edit failed. Wanted the field loop and offending span.

## Persistent records and Wasm

Rechecked on dc92ac9bdf9c69cb80b57c2959c232341494323a. Building the
eight-byte reproducer above with `--target=wasm32 --release --lean`
returned the following output.

```
wasm32 clang failed (exit status: 1):
<stdin>:1302:5: error: use of undeclared identifier 'LaserArena'
 1302 |     LaserArena l_0; l_0.data = NULL; l_0.len = 0u; l_0.cap = 0u; l_0.desc.drop_fn = NULL;
```

The standalone owner probe is below.

```
owner SecRecords:
	data: Arena[u8]=arena_new(0)
	fn put(s: Slice[u8]) -> bool:
		facets no_gc, fuel
		for i in 0..<s.len:
			if not data.push(s[i]): return false
		return true
	fn get(edit s: Slice[u8]) -> u32:
		facets no_gc, fuel
		if s.len<data.len: return data.len
		for i in 0..<data.len:
			s[i]=data.at(i)
		return data.len
```

`$LASER build own.lsrk --owner SecRecords --target=wasm32 --lean --release -o own.wasm`
returned `--target requires standalone check, verify, build or native test`.
Wanted the same ownership and arena lifecycle as native for lib.rs.
The Rust reference checks for wasm32-unknown-unknown. Native K owns both
maps and the flight set. Wasm evidence excludes them. The updated sibling
import support only admits public integer fields. SecSpot has a bool
and the helper signatures carry private rows or arenas, so the fixed join
remains necessary.

## Native coverage limits

The available host is x86_64 Linux. Windows Credential Manager calls are
the substance of windows.rs. Leave it untouched per PORTING.md. Five
OAuth cases require Apple, Android or Windows configuration, including
three macOS ACL tests. Linux cannot validate those filesystems, descriptor
semantics or platform stores. The host keeps descriptor and ACL calls,
lock lifetimes, canonical paths, symlink walks and platform-specific
recovery. The Linux adapter is an experiment only. It is unsuitable for
non-Unix builds.

## Record import on dc92ac9b

The lookup path for MemoryBackend::read_record wants a private position
and presence bit shared between binary search and mutation. A direct
import of even the public variant fails. In scratch, put the following
in spot.lsrk.

```
pub record SecSpot:
	index: u32
	found: bool
```

Use this consumer in spot_use.lsrk.

```
from "spot.lsrk" import SecSpot

pub fn sec_present(i: u32) -> bool:
	let spot=SecSpot(index: i,found: true)
	return spot.found
```

`$LASER verify "$LANE_ROOT/scratch/spot_use.lsrk" --lean` produced

```
spot_use.lsrk: K line 1: /home/ccheever/k-port/lanes/secrets/scratch/spot.lsrk: K line 3: public record fields require a fixed-width integer
```

Kept private records in types.lsrk and joined the native owner. Want
checked private construction, bool fields and record arguments between
files. This is an authoring limit. The joined native library works.

## Host boundaries by source

These are limits of the current experiment, separate from compiler
diagnostics. Running the tests only on Linux cannot establish full parity.

| File under src | What prevents a full claim |
|---|---|
| lib.rs | The portable target lacks the persistent arena. Rust holds the lock state, guards, generic closures, clock and result allocations. Native K owns the record sets and access decisions. |
| desktop.rs | The injected backend, descriptor opening, lock lifetime, OS errors and public serde traits stay in Rust. Slot workspace must fit the generated slice ABI. The malformed journal reason is generic and nested skipped fields are bounded. |
| file.rs | Path normalization, symlink and detour enumeration, platform identity, parent creation, read calls and actual sync still depend on the host. K sequences writes and ancestry checks. |
| file/directory.rs | Descriptor-relative operations, stamp extraction, ACL queries and platform recovery remain under the Rust platform modules. Linux cannot exercise Apple ACL or Windows identity behavior. |
| file/oauth.rs | Rust holds borrowed callbacks, pins, pending flag storage and actual locks. Attachment checks use platform identity. K decides acquisition, permit, retry and release requests for staged files. |
| file/oauth/tests.rs | The five excluded cases need target hardware or an OS environment with the respective platform APIs. |
| windows.rs | Entirely platform-facing. Native Windows store unavailable here. |

A broader comparison needs target runners and independent failure
injection at descriptor boundaries. The K replay observes public
outcomes and tests private order separately. It cannot attest to every
intermediate OS call. No pure K claim for those retained decisions.
