# Package port constraints

## Friction

Clang looked for wasm-ld-21. The first build printed `clang: error: unable to execute command: posix_spawn failed: No such file or directory`. A local symlink to the sysroot wasm-ld allows the same K to run on Wasm. The first archive probe passed --static-lib without its filename and printed `ar: error: unknown option -`. Supplying the archive path fixes that invocation.

## Host effects and backing storage

The injected evaluator, keyboard and browser traits, and the closure passed to serve_one_http, need an open callback.

```
pub fn ask(prompt: fn(u32) -> bool) -> bool:
	return prompt(1)
```

`laser check` gives `K line 1: [LSR0005] expected type; found \`fn\``. K issues a tagged request and consumes the completion. Rust calls the supplied trait or door.

```
record Saved:
	text: Slice[u8]
pub fn save(s: Slice[u8]) -> u32:
	let v=Saved(text: s)
	return v.text.len
```

`laser check` gives `[LSR1001] Error line 1:1 (0..13): record \`Saved\` field \`text\` stores a second-class view type (violates Law 1/2)`. An owned UTF-8 field with a scoped accessor would help with active callbacks, focused fields and accessories. Keep Rust backing for borrowed typed views across host calls and give K the transition decisions and byte ranges. The current integer record imports cannot carry a string.

### Prefix checks

```
pub fn test_prefix() -> bool:
	let s=b"cb"
	return not s.eq_at(0,b"http://localhost")
```

The first auth-session expansion failed 4/114 cases. Example from the grant matcher, `pilot=Err("Trap(Bounds { detail: \\"slice.eq_at(0, len=16) out of bounds (slice len=2)\\" })")`. Like Rust strip_prefix, a starts_with operation could return false for short text. I wrote explicit length guards before every prefix comparison.

### Test size and shared edits

The first single-function private vocabulary check failed with `[LEAN_CUTPOINT_FAIL] test_au_tags (line 1325:1 (334194..334224)) [fn_cutpoint]: Lean Checker rejected function \`test_au_tags\` cutpoints or acyclicity check (entire function mask revoked fail-closed)`. Splitting the same comparisons into ten-tag groups passed. I would like a location for the specific rejected cutpoint. This was resolved without removing a comparison.

In au_redirect, `edit raw, dst: Slice[u8]` made the second view read-only. The compiler printed `[LSR1003] cannot .tail_mut(...) on read-only Slice`. Writing `edit raw: Slice[u8], edit dst: Slice[u8]` worked. A diagnostic on the grouped declaration could show where edit stops applying.

## Portable stream storage

The door port implements LatestValueStream as door_latest over Arena[DoorRow]. The keyboard API needs this to survive across mutations. A minimal probe follows.

```
record Sample:
	id: u64
@export_abi
pub fn stream(id: u64) -> bool:
	var items: Arena[Sample]=arena_new(0)
	return items.push(Sample(id: id))
```

`laser build stream.lsrk --release --lean --target=wasm32 -o stream.wasm` printed

```
wasm32 clang failed (exit status: 1):
<stdin>:1314:5: error: use of undeclared identifier 'LaserArena'
 1314 |     LaserArena l_1; l_1.data = NULL; l_1.len = 0u; l_1.cap = 0u; l_1.desc.drop_fn = NULL;
      |     ^~~~~~~~~~
```

The portable keyboard implementation uses one caller-backed slot with explicit K writes and a saturated deadline. A portable owner with a borrowable payload would let it reuse the arena implementation directly.

## Generic serialization and injected interfaces

The packages expose Rust Serialize and Deserialize and take generic evaluators, stores and edges. K lacks those open interfaces.

```
pub fn emit[T](item: T) -> T:
	return item
```

`laser check typed.lsrk` prints `typed.lsrk: K line 1: use fn name(parameters) -> type:`. The adapters retain the Rust public types, generic derives and conversions to ModuleSchema, Value, ReducerState, DoorError and host arguments. K supplies the descriptors, concrete operation reply encoding and decisions. Rust retains the external secret store, door, browser, evaluator, local-server and reducer harness. A typed, lifetime-checked borrowing interface would allow replacing these projections.

## Evidence scope

The macOS-only Swift driver is not available on Linux. Its URL literals run against the Rust validator and K. No platform prompt or live identity provider runs. The supplied ignored registry tests stay ignored.
