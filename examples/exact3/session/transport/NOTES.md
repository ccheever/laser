## For the lead

Line.refused now uses shared/client_log.lsrk. The K owner still stores
each page of triples and message bytes. The adapter lends a contiguous
array of SesClientPage and opaque owner handles. K chooses its growth,
the target page, the visible prefix and each lookup. The live comparison
matched 1,000,000 calls including the complete refusal transcripts.

Client still needs an API Answer projection that retains all variant
payloads, transfers a matching result to Engine and spells an unexpected
answer exactly as Rust Debug. The log accepts the resulting text but
cannot derive it from a foreign Answer. Session API send and receive
and Engine conversions still run in Rust. Each message or checkpoint
must fit one u32 slice. The shared directory removes the aggregate
byte constraint.

For the isolated transport copy, please stage client_log.lsrk under
../shared in oracle/index.py prepare(), or set SES_SHARED to the
published shared directory. The regular joined build resolves imports
from their paths. The current session renderer includes transport.

For SES_TRANSPORT in checks/oracle/adapter, also link libline.a from
the native owner build and expose its generated host module and the
Send declaration in ses_bindings. The combined normal archive supplies
the ordinary functions. The current checks installer copies the adapter
files but its regular library has no native owner host module. See
oracle/run.py and oracle/adapter/install.py for the two build steps.
