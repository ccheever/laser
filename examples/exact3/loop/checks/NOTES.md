## For the lead

No change requested to types.lsrk. Use the sources in order as checks.lsrk.
The adapter will keep the original policy, trace and replay callers where
the corresponding K interface is unavailable. No dependent is listed at the pin.

Import text.lsrk and digest.lsrk from base snapshot 007. The lead's joined
base module and shared/tree_digest dependency already stage both.
lo_checks_step implements operation 5 for a serialized pack. Give it 18
state words and 64 bytes for the lower-case digest. State 16 holds the
temporary handle generation and 17 the pending finish status. Reply to
mkdir (18), open temporary (2), write (4), persist (8) and close (5).
A failed persist returns the handle for close. Cancellation waits for the
outstanding reply. A successful rename publishes even on late cancellation.

The combined check after merging 31a620780c stops at the inventory assertion
before building a graph. Remove the ten checks paths from the lead ledger
on adoption and reconcile inventory's duplicate rows too. The inventory
assertion and the dependent restriction are independent.

The checks module now imports lo_policy_row from policy.lsrk and
lo_digest and lo_content_key from tree_digest.lsrk. Stage the group
after policy and shared. Standalone tests import the unchanged
policy/lookup.lsrk fragment with LoSpan from ../types.lsrk, and
../shared/tree_digest.lsrk over the same digest.lsrk. No declarations
or group changes are requested. Trace and replay are absent here.
The calls to apple_trace and timings in for_gate still need their K
refusals and timing views. The unit calls still go through Units::owner.

The two cache key exports take concatenated bytes with a split point
(scope) or the length of the leading identity (key). Pass one name and
fingerprint span per input in BTreeMap order. Return values use the
shared scratch size or high-bit error convention. Unowned returns a byte
count for the first directory or all ones for covered names.

For a cache index, start with two zero words and a byte loan. Keep both
private to the cache. The header counts rows and bytes. Each row holds
a key span and a value slot. Insertion returns the slot or the requested
loan size with bit 63 for words or bit 62 for bytes. Preserve the prefix
during a retry. All ones refuses a malformed index. Lookup returns
0xffffffff on a miss. Replacing a key preserves its slot. Iterate the
pairs in order to encode the map. Releasing both loans and the value
projection retires the index.

A graph-only check is available as bash check.sh joined. It calls the
lead's group_source and probe in scratch, then Node on the release Wasm.
For the lead's joined.combined, after oracle/records.js run
`node checks/oracle/direct.cjs /path/to/loop.wasm` with the actual
temporary module path. It reads local JSONL, uses only the public exports
and prints the number compared. The seven-group graph passed all 481.
This leaves the combined inventory assertion and dependent gate open.
