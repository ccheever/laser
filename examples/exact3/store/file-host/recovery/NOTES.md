# Head selection and reopen

The slot scan protects the first, durable and retained heads. It picks
the first vacancy or the lowest generation with stable tie-breaking.
Slot 4 denotes no slot. The checked generation step reserves the
all-ones result for StorageFull. A sync can reuse its former durable
slot as witness only if it is outside the anchor. K compares durable
coverage against the current root and both named ends.

K derives certification ends for shared and separate logs, clamps
the newer head by the chain, accepts only the named zero-tailed
chain without a cut, checks space for a deferred floor and chooses
which copy to resume. A clean chain needs no resume. A retry cannot
re-admit the same covered group.

Rust owns slot storage and encoding, lease and log maps, the durable
publication sequence, observed failures, directory sweep and physical
repair. The adapter projects Option tags and scalar values from the
current Rust owners. A single K result selects the next branch.
