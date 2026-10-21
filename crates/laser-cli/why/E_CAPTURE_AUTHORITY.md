A function value captures authority excluded by its `uses` bound.

Widen the bound to include the captured capability, or pass that capability as an explicit argument. An omitted function-type bound is unbounded; its authority footprint is unknown.

See [LLP 0001.019](../../../llp/0001.019-six-composition-improvements.rfc.md#4-reusable-interfaces-seven-facets-hashed-with-authority-on-function-types).

Failing program:

```laser
fn accept(own callback: fn() -> size ! {io} uses clock) {}
fn build() uses net { accept(|| net.pending()) }
```

Fixed program:

```laser
fn accept(own callback: fn() -> size ! {io} uses clock, net) {}
fn build() uses net { accept(|| net.pending()) }
```

Related: `E_AMBIENT_AUTHORITY`, `E_CAPABILITY_NOT_PROVIDED`.
