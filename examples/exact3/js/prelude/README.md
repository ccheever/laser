# js/prelude in Laser K

Admission is synchronous and stateless across sources.

| Rust item | K interface | Ownership |
|---|---|---|
| FORBIDDEN_GLOBALS | jp_global | K owns four ordered UTF-8 names in read-only storage. |
| check_forbidden_globals | jp_check | K owns app admission, grants, ordered finding selection and fault span. Caller lends scratch through retries, copies the name before releasing the report and discards unpublished bytes on trap. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
