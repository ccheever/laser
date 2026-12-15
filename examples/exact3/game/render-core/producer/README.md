# Producer and registration

Run ./check.sh for the combined adapter, ./check.sh bench for the
isolated mip comparison. The direct replay has 1,598 rows. The
harness extracts the original decisions in scratch, with local
containers for fields the selected methods read. The Draw refusal
fixture replaces divergent panics with the corresponding branch
numbers. The integration uses the original refusal functions. The
slice bounds, stale epoch, bypass flag and cache combinations also
exercise private preconditions. No shader text or time splice code
is linked by the baked shader probe.

The root patches the producer API in a disposable workspace. The
host passes capabilities and identity into a two-word registration
lease. K selects the slot and reports stale access. The host keeps
the lifetime-bound mutable borrow. The data and callback boundaries
are listed for each source in coverage.csv.

## Shared registration

The header in [shared/registered.lsrk](../shared/registered.lsrk)
owns the renderer and slot identity and five registration options.
The renderer stores a separate [uniform state](../shared/binding.lsrk)
for all admitted producers. The first time request enables an extra
16 bytes in the shared writer. Only a requesting producer gets
the additional shader field and selection words. A failed admission
cannot change the writer. Rebuilding a device retains it.

The Rust glue holds the records returned by K, converts strings and
forwards the completed bytes to the GPU. It has no stored time
callback. The registration harness checks that suppressing the K
operations fails and that five valid but incorrect results also
fail the unmodified displayed_tick test.
