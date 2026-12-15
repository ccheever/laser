# Projection

## Friction

Clang returned “unable to execute command: posix_spawn failed: No such file
or directory” on a wasm32 build of order.lsrk. The native group links
the pinned rust-lld under the versioned wasm-ld name in scratch. The same
recipe works here. No compiler change requested for that environment.

### Independent slice edits

The Rust splice builder fills two outputs. This K shorthand fails.

```text
pub fn two(edit a,b: Slice[u32]) -> unit:
    b[0]=1
    return
```

The combined verify JSON contained LSR1003, “cannot write to read-only
slice parameter `held`”, with “If mutation is intended, declare `edit
held`. Each parameter needs its own edit.” Write
`edit parts: Slice[u32], edit held: Slice[u32]`. I expected a grouped
edit to cover both arguments. Explicit edits are workable.

## Integration

Stock and adapted Exact3 both stop with status 101 on the contract test.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The pin and fixture are left unchanged. The remainder of the engine's
typed row construction and structural handoff still relies on the Rust
ReaderProjection, NodeNumbers, HostRow and native table callbacks. The
core scene group lists scene_names.rs as untouched. The routes group
is absent at the first merge. Projection supplies a local order and
entry selector with reader loans. No complete standalone live engine
or fully K-owned scene payload store is available through those loans.
