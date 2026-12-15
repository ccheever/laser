# Package ownership boundaries

## Open serializer and deserializer types

Each lib.rs publishes types that implement serde's Serialize and Deserialize. The caller chooses the serializer, deserializer, value, error and borrowing lifetime. K can write concrete replies, switch on a known operation, or suspend to request an effect. None of these expresses a public implementation polymorphic over a calling Rust serializer and its associated result types. The bridge would need to expose generic trait implementations or a generated visitor interface with the same typed errors and lifetimes. The adapters retain those derives. This is the remaining language boundary for each partial row.

Package | Rust declarations at the pin | Share | Rust still handles
---|---|---:|---
local-auth | src/lib.rs 23–31, 33–38, 40–46 | 22/406 (5.4%) | BiometricStrength, EvaluationEnvironment, LocalAuthCapabilities
keyboard | src/lib.rs 19–26, 28–35 | 16/291 (5.5%) | KeyboardCurve, KeyboardMetrics
auth-session | src/lib.rs 25–31, 33–39 | 14/683 (2.0%) | AuthSessionRequest, AuthSessionResult

The counts include the affected declarations, derives and documentation, excluding blank separators. They measure source spans, not generated serde code. There is one reproduction per package under repro/serde.lsrk. Run `"$LASER" check repro/serde.lsrk` inside each package.

```
pub fn encode[S](serializer: S, tag: u32) -> S:
	return serializer
```

The checked file includes two comment lines. The compiler reports the following diagnostic on each file.

```
repro/serde.lsrk: K line 3: use fn name(parameters) -> type:
```

K owns the fixed package descriptor bytes and operation replies. The original ModuleDoor, L1 session, ModuleSchema and store take typed Rust values. The adapters project those values, lend backing across calls and perform requested host effects. The percentages above exclude that separate scaffolding. No general serde parity claim follows from checking the package operations.

## Friction

- An older compiler printed `use of undeclared identifier 'LaserArena'` for a local arena on Wasm. The new compiler builds the actual door_latest implementation. Keyboard restores the token and deadline into a two-row local arena for each transition. The persistent state is an indexed slice. Destruction clears that state without allocating.
- A saved `Slice[u8]` field failed with LSR1001. The new representation uses offsets and presence flags. The caller reifies the typed Rust view. Open effect callbacks such as `fn(u32) -> bool` failed with LSR0005. Package decisions use operation tags and consume completions. Callback and slice syntax are no longer blockers for this approach.
- The original auth-session replay failed four short-prefix cases with `slice.eq_at(0, len=16) out of bounds (slice len=2)`. Guard lengths before comparing. A nontrapping starts_with would simplify that code.
- Grouping two mutable loans as `edit raw, dst: Slice[u8]` produced `[LSR1003] cannot .tail_mut(...) on read-only Slice`. Repeating edit and the type on both arguments works. A grouped-declaration hint would help.
- The large error vocabulary check hit `[LEAN_CUTPOINT_FAIL] test_au_tags`. Splitting the comparisons into smaller functions preserved all assertions. More precise cutpoint diagnostics would help.
- The first archive and linker probes failed with `ar: error: unknown option -` and `clang: error: unable to execute command: posix_spawn failed: No such file or directory`. The driver passes an archive filename and finds the bundled Wasm linker when necessary.

## Platform coverage

Linux excludes the macOS-only ignored Swift driver. Its URL literals are included in the validator replay. No OS biometric dialog, identity provider or browser was driven. The auth-session integration exercises the local TCP server. The registry's ignored platform tests remain ignored.
