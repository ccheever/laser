## For the lead

The access adapter now builds the six owner files in owner/order.txt with
the six kernels from join.txt. It imports the eight published modules
directly. The same records pass the standalone consumer tests. No shared
layout change is necessary for the group build.

Please extend oracle/combined.py to take the additional production list
from access/owner/order.txt, hoist its imports and merge them by module
and symbol before removing group imports. The joined build currently
keeps only selected symbols from shared, native_result, context and
provider. The exact import lines are in the owner files. The unchanged
providers already staged by seams.stage are sufficient. Keep
shared/hazards.lsrk beside the generated unit, distinct from the group's
input file access/hazards.lsrk. The current join still builds the six
kernel files for other callers.

I tested that change in scratch using access/oracle/joined.py after
the normal joined build. All 1,254 native rows matched byte for byte
and all 150 wasm32 tests passed with the extra owners linked. The
group README gives the commands.

The live queue supplies one completion event at a time. At present the
scratch overlay converts the front plus the following loans into
GvFlightEntry and GvEncoderLease inputs. A native command buffer is
enough to disambiguate encoders while held. The actual generic pool
destructor remains with ffi/commands.rs. The group cannot inspect
PoolCache::InFlight's private pool handle. For a common queue adapter,
please pass the real pool identity and dedicated flag from the commands
owner, along with encoder index and the completed serial. Preserve
unaccepted resource owners through terminal loss. Typed native handles
and physical teardown belong to those callers.

GvRead.readback is a u32 slot. The K transfer owner keeps each full
64-bit readback ID in that slot. Carry the slot table with the flight.
The four-entry linked and targeted projection remains byte-compatible.
