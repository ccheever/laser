## For the lead

Use sources.order and oracle/render.py. Copy checksum.lsrk and radix.lsrk
from vendor/base to the module directory if they are not yet staged.
No layout changes requested.

The joined suite currently selects group renderers by name. Add
`"transport"` to the tuple that uses oracle/render.py in cases()
in session/oracle/suite.py. No source transform beyond the normal
vendor and import handling is needed. The client file also uses the
private completion check from directories.lsrk. Both names in
sources.order after the vendor entries must be in the same module.

I staged checks, archive, sources, waits, carriers, transport, jobs and
editing via combined.assemble in scratch. The resulting session.lsrk
had SHA-256 57526da26b42bc9ccf861b68de1146e8f23fcd88dba2f56b35c7c9ee028f5b5e.
Both targets verified with Lean at 3,436 approved sites of 5,740.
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
