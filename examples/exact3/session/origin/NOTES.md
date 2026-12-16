# Joining origin

Use sources.order and oracle/render.py replay(). The import names
carriers.lsrk and transport.lsrk resolve to the sibling groups in the
combined root. The group runner stages startup and directories with
their base providers. It removes the SesCapability import used only
by the rest of the carrier group. The unchanged engine/origin-start
K provider and its Rust ABI adapter build as a separate library.

## For the lead

No change to types.lsrk requested. The group uses SesRequest and
SesCompletion for launch. The generation and serial belong to one
private launch. Register the arm callback only on carried paths.

The origin group imports no new shared layouts. Keep the private
20-word engine/origin-start frame inside its dependency archive. Do
not add that archive's build inputs to sources.order. It has its own
engine and store declarations, outside the joined session graph.

The portable check needs ../types.lsrk and ../../base/snapshot.
The sibling provider files in vendor/session are byte copies checked
against the original whenever the sibling is present. All product imports of the two group providers use the
group name so the ordinary join resolves them in place.

The new directory.lsrk file has no imports. It selects metadata,
link and ancestor operations. K requests file operations synchronously
and never retains a path view after returning. The nine-group
library built on native64 and wasm32. See oracle/joined.json for
the exact provider hashes, commands and Lean counts.

The origin closure still needs the live compiler, engine, typed
writer and launch providers to release its Rust handles. The
observer payload is a registered host callback with a K-owned
one-shot slot. The unfiltered tests require writable absolute /tmp
fixtures and ps. The lane profile refuses them even for stock Rust.
