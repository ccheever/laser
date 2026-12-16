# Joining launch

Use sources.order and a single unchanged ../types.lsrk. The base
providers are from snapshot 007. The renderer reads the committed
vectors and has no Rust dependency. The startup and process epochs are
separate. A request may consume only its exact matching completion.
Private socket paths and response channels stay with the host adapter.

## For the lead

No layout change requested. The live integration still needs the
resident, hosting and origin implementations in the group table.

The current lead suite renderer enumerates groups explicitly.
Add launch to the tuple that uses oracle/render.py in
session/oracle/suite.py::cases. No new record layout is needed.

Launch consumes SesRequest, SesCompletion, SesBegun, SesAppPlan, SesMsg
and SesAsked directly. It has no import of the carrier group's private
process selector. The operation codes in startup.lsrk are local to a
frame. Session/epoch pairs in the Rust harness are local to an isolated
synchronous stack. A shared host must allocate those IDs per live frame.

The queue rows are private to launch. Sequence, relative monotone
deadline, asked flag, occupied flag and both links live in K. The
adapter retains the native tell and the typed condition or answer.
Keep jobs' deadline in the inbox wake comparison. No concurrent
admission is valid while either queue is being scanned.
