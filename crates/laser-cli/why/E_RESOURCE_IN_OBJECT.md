An object field holds a resource owner.

An object is shared through copyable handles, so a resource stored in one of its fields would have no single accountable owner to close it. An object may hold a resource only as `Handle<R>`; the owner stays in a value or a `using` binding. See [LLP 0001.002](../../../llp/0001.002-fire-language.spec.md#85-legal-combinations).

Failing program or invocation:

```laser
type Holder = { scope: Scope }
fn main(caps: Caps) { let h = Holder { scope: Scope.new() } }
```

Fixed program or invocation:

```laser
type Holder = { scope: Handle<Scope> }
fn main(caps: Caps) ! {async} {
  using scope = Scope.new()
  let h = Holder { scope: scope.handle() }
}
```

Related: `E_RESOURCE_UNCLOSED`, `E_RESOURCE_IN_REGION`, `E_OBJECT_IN_FROZEN`.
