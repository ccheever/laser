A tile instance needs exactly its declared parameters, each a positive i64.

Tile files declare both problem dimensions and schedule dimensions in `params`.
Validation checks a concrete instantiation, including tile shapes, grid,
ownership, masks, and bounds. Supply every declared name with `--param`;
undeclared names and zero or negative values are rejected too.

Failing invocation:

```sh
laser tile check crates/laser-tile/examples/vector_add.tile
```

Fixed invocation:

```sh
laser tile check crates/laser-tile/examples/vector_add.tile \
  --param N=37 --param BN=8
```

The same parameters are required by `tile emit` and `tile run`. Lowering
options use `--threads N` and `--scalar`; they are separate from the file's
declared parameters. See the [tile semantics](../../laser-tile/SEMANTICS.md).
