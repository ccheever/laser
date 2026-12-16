# Region cases

## For the lead

No schema change requested. The test group joins no production fragments.
Use the existing session helpers, the catalogue adapter and the native
reader selection from native/tables.lsrk. The latter is reachable even
without an exact_native host.

When combining the evaluator's standalone facade with the session, export
the original type with `pub use exact_core::vm::action::ValueError;`.
The standalone mirror fails at the argument and write boundaries even
though its three variants are identical. The scratch adapter preserves
the K value check.
