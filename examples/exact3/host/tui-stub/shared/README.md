# Cross-group ownership

Published interfaces are in ../EXPORTS.md and affected paths are
in ../SEAMS.tsv. Waiting counts are from the inventory commit and
overlap. The coverage tables remain the source of row status.
The public shared descriptors in ../types.lsrk retain their original
field order. The caller creates arenas and passes them by edit loan
to the owning module. No slice or pointer is stored in a row.

Run ./check.sh for the sibling text tests and the policy and helper
controller tests on optimized native, sanitizer, Pilot and Wasm.
The crate-level ./check.sh also compares the live VM and the policy
against unmodified Rust, compiles the net library offline and forces
each of seven bindings both to skip K and to replace K's answer.
No TCP operations are performed.

To repeat a changed implementation's mutation run from the crate root,
use ./shared/check.sh mutate shared/text.lsrk, serve/policy.lsrk or
serve/effects.lsrk, specifying the paths as separate arguments. The
samples for these three files were recorded under compiler update 6.
The pre-existing implementation samples retain their update 4 results.
