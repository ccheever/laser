# Publication handoff

## For the lead

Keep the frozen AhFlightState layout. Flight commands use
ah_flight_drive. Acknowledge-in-flight starts at 5 and the copy
helper starts at 8. It receives copy request 43 before settlement.
The session retains an 18-word loan. Theme notifications still come
from the session. No change to types.lsrk is needed.

The joined adapter now keeps both substitution points required by
oracle/navigation.py. Run navigation.install_visits after installing
the group adapters. It installs the one shared visit bank in Session,
connects flight operations 25 and 26, and connects the delta reader.
The isolated group uses the reference session layout for owners that
have not been installed. Its popped-visit conversion lives only in
oracle/standalone.rs.

Delta's Roots keeps the directory private. The scratch installer
adds an immutable flight_loan method inside the disposable delta
module so ah_flight_roots receives the actual directory and backing
word count. A public loan of these two arguments from the delta
owner would remove that small extension. Text's reset operates on
the existing two-word cursor. Request 13 clears the dialog projection
and byte extent independently of the open stack.

All 16 listed interfaces have consumers. One limit remains for
arbitrarily large sessions. AhPoppedVisits.count is u32 and the
navigation provider publishes in one call. AhFrameStore.used and
limit also describe a single u32 prefix. For logical values beyond
one slice, the owners would need u64 totals and offset-based chunk
publication and reads, with commit after the final chunk. The
flight byte copier splits its input. It cannot extend a prefix
which a producer has already refused. No such giant allocation was
attempted in these tests.

The two APK files still need real Android observations. The reverse
Cargo tree has no dependent package. Keep flight at rung 2.
