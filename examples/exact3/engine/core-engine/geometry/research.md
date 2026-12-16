# Geometry replay notes

The original portable target includes eleven tests assigned to viewport.
The geometry collector runs the remaining 68 portable tests. An explicit
EnvViewport call did not dereference the observing wrapper and rustc
reported E0277 at ce_geometry.rs:277. The capture now sends that call
through the wrapper's inherent method, which forwards to the same trait.
The separate original Cargo target keeps the explicit call unchanged.

The first successful capture produced 430 engine observations from 62
of the 68 cases. The roster assertion caught the six tests with no
environment call. Five compile source documents, two of those also
inspect route or plan results, and one calls layout math directly.
A Rust test's presence in a passing Cargo roster does not establish
that any of its inputs reached K.

The owners case issues six compile requests that expect attribute
errors. Its supplementary observation records each original source,
the exact attributes, id, message and StyleId. The tags stream contains
literal strings or opaque expressions. The driver invokes the existing
lowerer operations for owner conflicts and style validation. Source
files under vendor are unchanged. The selector imports only reachable
declarations, expanding tabs in the scratch join to match the lowerer's
two-space indentation. The schema image and byte primitives come from
the other checked-in providers. These tests make no coverage claim on
contract or layout production code.
