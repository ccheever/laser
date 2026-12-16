# android/hello in Laser K

Android-only JNI exports come from the session macro.

| Rust item | K interface | Ownership |
|---|---|---|
| android_jni!(links) | Android session JNI adapter | JVM and Android session own handles and generated linkage. |
| build::main | ah_watch, ah_missing, ah_step | K controls plan admission and Cargo requests. Host owns filesystem and environment. Plan and link services own decoded storage and generated code. |

This is the target interface. See coverage.csv for the implemented scope.
Set RUST_TREE to the pinned Exact3 workspace and source the toolchain environment.
Run ./check.sh for evidence, ./check.sh k for K alone and ./check.sh bench for paired samples.
