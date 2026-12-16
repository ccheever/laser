# Test262 port observations

## Path selection

The first operation borrows a UTF-8 path for one call and neither
allocates nor holds a filesystem handle. The Rust sample exercises both
the positive paths and fixture exclusions. The explicit cases cover
staging, suffix and prefix boundaries. Rust str arguments provide the
UTF-8 guarantee at this boundary. Lean leaves a runtime bounds check
on the staging comparison. No error is represented as an empty path.
The selector alone says nothing about ledger equality or VM execution.

## Dependencies

The exact-js-test262 manifest is independent of the parent workspace.
It uses Oxc for syntax and static reference information, ibex3 to
compile, verify and evaluate, and plan and js/value for the public
engine traits. None of those operations can be credited to a runner
that only invokes them. No reviewer was requested under the lane fence.
