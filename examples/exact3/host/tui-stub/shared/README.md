# Cross-group ownership

Published interfaces are in ../EXPORTS.md and affected paths are
in ../SEAMS.tsv. Waiting counts are from the inventory commit and
overlap. The coverage tables remain the source of row status.
The public shared descriptors in ../types.lsrk retain their original
field order. The caller creates arenas and passes them by edit loan
to the owning module. No slice or pointer is stored in a row.

Run ./check.sh for the sibling text tests and the policy, control
payload and helper tests on optimized native, sanitizer, Pilot and Wasm.
The crate-level ./check.sh also compares the live VM and the policy
against unmodified Rust, compiles the net library offline and forces
the helper, credit and retirement bindings both to skip K and to replace K's answer.
No TCP operations are performed.

To repeat a changed implementation's mutation run from the crate root,
use ./shared/check.sh mutate shared/text.lsrk, serve/policy.lsrk,
serve/effects.lsrk or build/payload.lsrk as separate arguments. The
samples for these four files were recorded under compiler update 6.
The pre-existing implementation samples retain their update 4 results.

## Published row checks

The catalog maps a seam to a file and to the public row and its
operations. Put each module beside its imported siblings in scratch.
Run ../check.sh seam from here to check the published modules on native
O3, ASan/UBSan, Pilot and Node Wasm. That mode uses cached contracts
only for the identical compiler, Rust pin, host and input hashes.
The normal crate check also verifies those hashes. It always rebuilds
the joined program and exercises the linked consumer. Each changed
contract runs separately on all arms before its evidence is refreshed.
Run `./check.sh rows mutate` followed by module names to renew just
those modules' samples.

The sample TSV files retain kmutate's first verdict. If changing a
precondition from strict to inclusive survived the valid-input suite,
the check separately invokes the actual out-of-range call on the
original and changed modules. An equality case must report a contract
violation before any write. The changed program reports a bounds trap
instead. The checks record these additional refusals separately.

Roles in text and artifact rows are local. Artifact mask bit 1 denotes
plan bytes and bit 2 bytecode. A present empty span is distinct from
an absent one. An artifact edit appends a new byte range and changes
only that side of the row. Earlier copies remain valid until reset.

## Import order

Run ../check.sh prefixes to repeat each cumulative set of shared imports
in publication order. The first graph uses text alone. Each following
graph adds the next catalog entry and retains every previous test.
The command records the input digests and case counts in prefixes.json.
The policy uses the text layout and is exercised by the joined helper
tests. The crate check builds the final graph with the seven groups,
then replays every sibling test separately. The cumulative cases and
the isolated runs duplicate tests from the final graph.
