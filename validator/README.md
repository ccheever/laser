# validator

Lean 4 development for [LLP 0002.003](../llp/0002.003-validated-native-backend.rfc.md):
the Arm64 instruction semantics of only the instructions a showcase image uses,
its hardware conformance harness, the systems fragment, and the theorem that an
image's encoded words refine the fragment program. Pinned to Lean 4.34.1 with
no dependencies, like [semantics/](../semantics/README.md).

Build with `lake build` from this directory.
