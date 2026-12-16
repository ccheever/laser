# apps/hello/data in Laser K

Hello has no fields or mutable state.

| Rust item | K interface | Ownership |
|---|---|---|
| Hello, Default, Clone, Copy | implicit unit | No allocation or disposal for a receiver. |
| DataSource::query | hd_query | K publishes UnknownSource with a copy of the complete UTF-8 name into caller storage. Arguments are never read. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
