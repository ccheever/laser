## For the lead

The agent group uses the shared tool batch and typed extraction interfaces.
The current v1 input range needs no change. The lane reports physical
line counts per the brief. The manifest row has 848 physical lines or
849 including the final empty segment counted by SEAMS.tsv.

Both seams are adopted. In the merged group, cli_append_tool and
cli_commit_checked in agent_manifest.lsrk cover the lead's commit.lsrk
operation. cli_web_manifest in web.lsrk covers web_rows.lsrk. The
adapter links one implementation of each. The two extra public web
faults, the three commit faults, the upstream whole-tuple transcript
and the malformed transaction checks run against those same functions.
The platform and web consumers also use the typed shared rows.

Both unmodified Contract runs abort in the it target. The agent group
runs the complete target by partition after that abort. For the aggregate
check, see oracle/recovery.py for a way to collect the remaining cases
without changing stack sizes. The depth case to isolate on this host is
stack_depth::deep_whens_fit_a_small_stack. The three agent cases execute
before the abort. The unsaved cases follow it.

The five record-to-JSON writers now accept text in pages. Their K
operation only copies key and string bytes by ordinal. Calling K on
each page preserves that mapping. No decision depends on a partial
key. Readers, hash functions and projections that inspect text do
need its contents. For those operations the needed change is a segmented
transport. Keep the u32 row handles and add a segment directory with
a u64 logical base and u32 loan length per segment. A text span or
subtree crossing a segment needs a u64 logical start and count and an
operation to request the next loan. Current v1 offsets remain local
to one immutable tree. There is no oversized-input claim.
