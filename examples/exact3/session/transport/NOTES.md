## For the lead

Use sources.order and oracle/render.py. Copy checksum.lsrk and radix.lsrk
from vendor/base to the module directory if they are not yet staged.
No layout changes requested.

The joined suite currently selects group renderers by name. Add
`"transport"` to the tuple that uses oracle/render.py in cases()
in session/oracle/suite.py. No source transform beyond the normal
vendor and import handling is needed. The client file also uses the
private completion check from directories.lsrk. Join absolute.lsrk, directories.lsrk and client.lsrk in that order.

I staged checks, archive, sources, waits, carriers, transport, jobs and
editing via combined.assemble in scratch. The resulting session.lsrk
had SHA-256 606ece156688f6df8fd62b09912e6241262fda292823b9f941eb27073b198344.
Both targets verified with Lean at 3,496 approved sites of 5,831.
The group's check uses the cached browser and TypeScript helpers locally.

The transport client now retains SesClient and SesRequest in
SesTransportLine. Its three arenas contain checkpoint bytes, message
bytes and typed SesTransportFailure rows. Use the owner methods within
a call or build the native owner as in oracle/run.py. The leading
transport function names remain available inside the joined module.
For a future shared projection, please coordinate a session API Answer
tag and payload index with a lossless diagnostic spelling for the
mismatch path. The current API port keeps the Rust Answer. There is
no local redefinition of it.
