## For the lead

Remove the nine loop/src/defects.rs and loop/tests/defects_census rows from
the top-level ledger when the group lands. No changes to types.lsrk.
The artifacts group is absent at 31a620780c. Its Guard and
Targets calls and Units::load remain external services until integration.

The combined check of 31a620780c stops on inventory rows in both ledgers.
Stage unit_catalog.lsrk and types.lsrk unchanged. The shared digest
dependency is the same snapshot as process/vendor/base/digest.lsrk.

The new owner imports LoDefect and LoDefectRecord from types.lsrk.
Keep the existing catalog. A Guard service must support preparation
under a private target, guarded command execution, and finish after
an unsuccessful build. The measurement callback needs the final-step
flag and the observed bytes before the process log is decoded.
The u32 published count in LoProgress also needs a continuation
contract for a single file exceeding 4 GiB.

## Operation contract

Text fields at the scalar ABI use the catalog's packed LoSpan convention,
start high and length low. All ones means absent. The seven spans of a
defect follow LoDefect field order. The ten words of a record follow
LoDefectRecord, with exit stored as low 32 bits or the absent word.
All offsets are into the text loan of that invocation. Under-capacity
text writers return the required size. Discard short writes.

Step 3 takes a first-use u32 index per selected row. Callback flags 1, 2
and 3 request execution, reuse and recording an unstarted row. Result is
the status literal index and transferred is the optional unavailable
code. All ones means no exit code. The word 0xfffffffffffffffe
means the lookup failed before execution. Lend one byte of scratch
per selected row throughout the job. A completed execution sets its
byte to one. Refused lookups and skipped rows leave zero, so a repeat
after an interruption is skipped unless the key actually ran.
Flag 4 requests the final identity check. State words 16 to 20
hold operation, cursor, interrupted, any qualified and common code.

Step 4 takes the default-path flag and body size as little-endian u64
words. Flags on rename distinguish replace from no-clobber. Host operations
are synchronous. The temporary file is local to one invocation. State
words 21 to 23 retain replace, cancellation and ownership until cleanup.
A stale reply returns zero without advancing the waiting state.

Step 2 borrows one little-endian word indicating a build step. Callback
flags 1 and 3 check interruption, 2 checks requirements, 4 builds, 5
reads through the measure driver, 6 finishes the guard, 7 reaps and 8
samples interruption after cleanup. The failed build completion retains
a guard only when a guard was actually returned. Operation 1 and individual
classification operations are synchronous. Send action 2 before
starting a callback or after returning its completion. A pending
cleanup still needs its matching completion after cancellation.

The decoder imports the same sorted TOML reader and schema 9 as the
lead's joined base. The digest now imports digest.lsrk directly from
the graph staged for shared/tree_digest.lsrk. No extra archive is needed.


## Retained results

The host lends raw storage selected by step 3 word 5. Capture phases
0 through 3 are requirements, build preparation, preparation and check.
Phase 4 stores a lookup refusal. The capture flags are the seven low
classification bits and a high bit for a failed cleanup. On return the
required length covers the reason and any 64-byte hex digest. Retry
only the projection when growing storage. Keep the process byte loan
through the last use of the key.

The five run words are judgment flags, optional exit, optional
unavailable exit, reason length and captured byte length. Flag 16
marks a lookup refusal. Step 3 selects the first slot on a repeat.
Emit consumes the seven original row spans, revision, tree and those
loans. Its five answer words are required scratch, refusal and JSONL
sizes, status and the unavailable word. Status 1 requests capacity
and 2 rejects a bad projection. Only a zero return commits the answer.
A skipped row ignores the earlier refusal. A repeated valid run is
judged again for the new seed without starting another process.
