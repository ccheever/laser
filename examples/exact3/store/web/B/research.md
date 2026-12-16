# Memtable study

The comparison uses the unmodified private rows module and the public
store crate from the pinned checkout. The lead had already implemented
the scalar and slice kernels and 21 vector cases. This pass retains
their join order and isolates rows in a separate overlay. The directory
and layout graph examples motivate keeping handle identity independent
of a temporary loan. No code from those examples is needed.

## Baseline protocol

Use the Indexed operations from replay_law at the full frozen log size,
normalize batches with the original API, then gather, order, scan every
edit and drop the generation. Charge byte copy, storage, checking and
FFI calls. Prepare input before timing. Use the same executable and
the reference thread-local allocation meter for both implementations.
Check the scan and accounting results for equality. After one warmup
alternate execution order over nine pairs. Report raw elapsed ns,
allocation count and peak live bytes. This is a shared-host baseline,
with no shipping or speed claim.

## Initial slice

The pinned Rust store and web host passed 347 unit, three allocation
and 106 host tests. The 21 existing cases replay in isolation on the
current three arms. The join with vendor code, types and A has 666
approved and 500 residual sites for each target. This alone does not
test the search work counter or every refusal.
