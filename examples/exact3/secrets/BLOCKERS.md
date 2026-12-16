# Remaining secrets boundaries

Update 7 reproductions use the compiler selected by the port environment.
Run them from examples/exact3/secrets. Rust line numbers refer to the
assignment inventory. Counts below are the identified regions directly
affected by the named limit. They are lower bounds, not estimates of
all retained host code.

| Rust source | Missing capability or environment | Affected lines | Minimal K case |
|---|---|---|---|
| src/lib.rs | Persistent owner calls on wasm32 | 254–282 and 308–313, 35/599, about 6% | repro/owner.lsrk |
| src/desktop.rs | Generic serde serializer and deserializer entry points for public types | 67–74 and 155–160, 14/753, about 2% | repro/serializer.lsrk |
| src/file.rs | Windows handle identity and writable reopen completions | 396–397 and 480–525, 48/619, about 8% | repro/file.lsrk |
| src/file/directory.rs | Platform ACL and permission-anchor recovery operations | 896–916, 931–1059 and 1062–1260, 349/1261, about 28% | repro/directory.lsrk |
| src/file/oauth.rs | Non-Unix attachment locking, link-count and marker completions | 141–144, 195–200 and 324–332, 19/466, about 4% | repro/oauth.lsrk |
| src/file/oauth/tests.rs | Apple, Android and Windows target runners | 626–662, 715–726, 866–885, 887–932 and 1219–1238, 135/1442, about 9% | repro/platform.lsrk |
| src/windows.rs | Windows Credential Manager | 143/143. Platform interface left untouched under PORTING.md | repro/platform.lsrk |

### Persistent storage

`$LASER build repro/owner.lsrk --owner SecRows --target=wasm32 --lean --release -o "$TMPDIR/owner.wasm"` returned

```
--target requires check, verify, build or native test on a source file
```

The real SecRecords session retains sorted keys and values between
operations. A freestanding K call can own a temporary arena. That permits
the complete memory replay on Wasm. It does not expose a persistent
session to the Wasm host. Native uses the owner. The lock bit stays in a
Rust mutex required by the upstream layout test. K requests acquisition,
release before callback and reacquisition before publishing. Rust owns
guard drops, clock reads, caller closures, and returned strings.

### Desktop interoperation

`$LASER check repro/serializer.lsrk` returned

```
repro/serializer.lsrk: K line 2: use fn name(parameters) -> type:
```

SecretScope and FallbackJournalEvent retain the original public serde
derives. Their caller can supply an arbitrary serializer or deserializer
and choose its result and error types. A closed tag set cannot express
that interface. K handles the store's own JSON bytes. ChecksummedSlot
survives only in the upstream test build for its direct serde assertion.
The Rust oracle's private copy is only for comparing answers.

Malformed journal lines return the Corrupted variant. The adapter still
uses a generic reason where serde exposes detailed diagnostics and
positions. This is a known difference. The generated check compares
journal acceptance and decoded fields. It does not establish error-text
parity. K now owns slot bytes and indexes in local arenas. Its output
bound is input bytes plus six times the incoming key and value bytes
plus 128. The three u32 offsets per possible pair limit input to
2,147,483,645 bytes under a u32 byte budget. The output must also fit a
u32 length. The boundary tests use synthetic lengths. Real multi-GiB
allocation and equality with Rust at those sizes remain unverified.
The packed record owner also uses u32 lengths. A storage failure can
produce an I/O error where a larger Rust store would still work.

### Files and native target tests

The four small host cases compile with `$LASER check`. Each consumes the
facts the absent platform must supply. No compiler error is claimed for
these cases. The missing evidence is an actual Windows handle, Apple
ACL, Android device policy or non-Unix filesystem operation, depending
on the test. Simulated values do not cover descriptor lifetime and races.

Current host code also traverses symlinks, makes parent directories,
opens and verifies descriptors, checks ACLs, supplies lock and pin
lifetimes, holds pending-discard storage and performs sync. Some of its
early returns and OS error mapping remain in Rust. The K request loops
and tests cover specific decisions only. Remaining Rust is excluded
from claims even where Linux exercised it.

## Friction

* The previous eight-byte arena accepted a ninth byte on both native
  arms while Pilot refused it. The same test now passes and is required
  in oracle/memory_cases.lsrk. No simulated limit or expected failure.
* Previously an internal Wasm arena failed with
  `error: unknown type name 'LaserArena'`. The memory test now builds
  and runs on Wasm. The persistent owner is the separate issue above.
* Binary lookup wants a private index and bool presence result. Joined
  types.lsrk, memory.lsrk and owner.lsrk retain one private declaration.
  Earlier releases needed a local for `for i in 0..<row.key`. The current
  compiler accepts the field form. Keeping the local is harmless.
* A 128-element closing-delimiter stack refused deeply nested ignored
  fields. Use base 007 base_ignore and retry with a local arena slice
  after stack exhaustion. The retry owns its arena for the call.
* Earlier direct rustc runs hit E0514 and E0463. The oracle now links
  with offline locked Cargo. Clang's wasm-ld lookup uses a local link
  to the pinned toolchain's rust-lld when available.
* Under shared disk load even the unchanged kmutate control took 233 s.
  The ordinary mutation gate now separates faults by unique function
  names within one compile per group. Each fault must have its own
  failing replay, and an unchanged test failure rejects the run.

* K can now lend an edited arena to the slot helpers. Calling
  `as_mut_slice()` on the u32 offsets gave
  `[LSR0107] unknown Arena method as_mut_slice`. Passing
  `edit tape: Arena[u32]` and reading with `tape.at(i)` works. A
  general typed slice would let the same sort accept caller memory.
