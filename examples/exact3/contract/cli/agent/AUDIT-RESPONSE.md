# Response to the agent group audit

The review found no disagreement with Rust. Its four findings concerned
which changes the check could detect and which execution produced the
evidence. The two implementation rows remain complete at rung 2 for
the CLI v1 inputs. The three original tests remain replayed at rung 2.

## F1 · Container digests on addNote

The Rust driver now changes the second tool's face to `{"digest":{}}`
and `{"digest":[]}` after the first tool has committed. Both records
in oracle/manifest.tsv contain Rust's exact refusal.

    tool `addNote` face `digest` must be a string

The fixed cases also include a valid stamp, absent digest, number,
empty string and wrong string. The generated sweep now varies the
bad digest among a string, object and array. The exact-size error loan
is filled with invalid bytes before retry to catch partial rewrites.

After normal replay, check_m5 changes only the scratch copy of
agent_manifest.lsrk, from `face[tag]!=6` to `face[tag]<6`. The check
requires precisely the two container cases to fail with false results
on native O3, sanitized native and Pilot. A build failure, trap or
exhausted fuel cannot satisfy it. The normal implementation was correct.

The other surviving review change (M10) replaces checked subtraction
with wrapping subtraction at faces.lsrk line 35. The directory builder
records plan[1] before appending type words and plan[2] after them.
Every valid directory has plan[2] >= plan[1]. Subtraction cannot
underflow, including when the type table is empty. The separate
mutation-survivors.tsv tracks the seeded kmutate samples.

## E1 · Mutation provenance

The old routes, schema and tool_schema samples imported a different
manifest writer. The old replay key did not establish which dependency
tree was tested. Those samples and the other historical tables are
excluded by oracle/mutations.py. Each new record contains the original
command, both pins, individual hashes of every staged import, generated
test, transcript, Wasm and native runners and kmutate executable, the
combined hash, stage counts and a hash of the fault table. The verifier
checks the entire input map and the survivor ledger. A forced run uses
CLI_FRESH_MUTATIONS=1 or a comma-separated list of module stems.

All five transcript families changed. In addition to F1 they now cover
duplicate keys with escaped spellings and malformed values, top-level
versus nested digest removal, a truncated versus complete send after a
load, Unicode name lengths and whitespace, and duplicate web doors.
Each module uses its own fixed Wasm replay first. Only survivors and
the unchanged control need the native, sanitizer and Pilot command.
The twelve fresh sweeps rejected 455 faults in the Wasm stage.
The other 20 survived all arms and match the ledger. None timed out.
The three samples named in the audit account for 117 refusals out
of 120. The check of the archived records tested 286 individual input
changes across all twelve keys.
Run `python3 oracle/verify_records.py` after staging to exercise archived
reuse, individual input changes, metadata edits, a damaged table and
both force switches without seeding more faults.

## E2 · K answers in the measured processes

oracle/witness.py copies only the generated test bindings and adds
hooks after successful FFI status checks. The installed adapter and
benchmark use the original bindings. For every normal vector and every
generated plan, oracle/witness.rs requires a start, checks prepared and
committed tool counts, and compares the public return with the exact
digest or error bytes delivered by K. It verifies completion and hashing
on success and absence of both after a face refusal.

In the same process it repeats the first 32 successes and refusals and
every 1,024th result of each kind. The repeat changes one byte at the
binding. The return must carry that byte, and after undoing the change
the entire result must equal the unmodified result. Both commands also
run with the reviewer's probe-aware bypass and with a substitution of
the Rust answer after K returns. Each must exit 8 for the specific
missing start or discarded answer. The original probes still run.

## E3 · Reproduction and scope

Run `./check.sh` with the pinned tools and trees in the environment.
The full run includes binding_boundaries, the group checks and both
Cargo suites. `./check.sh --group` omits the suite steps. Set
CLI_AGENT_EVIDENCE to a writable scratch file to keep the checkout
read-only. The check verifies the lead's vendor/base against the
newest published snapshot. There is no private agent copy. An
independent build from an archive of the group and its K imports,
with RUST_TREE and EXACT3_BASE unset, produced all 12 static libraries
and binding files. The obsolete focused.json snapshot of the shorter
pre-audit adapter run has been retired.

The read-only group rerun used a fresh work directory. It verified
all 12 archived samples, ran 368 tests per arm, recorded the binding
checks and all four million-input comparisons, and finished with
an empty failure list and no rung-3 steps. The full check separately
records its actual Cargo steps, including nonzero exits.

The five to_json record conversions now send keys and strings to K
in UTF-8 pages of at most 8 MiB. A u64 cursor tracks the logical input.
K determines the result layout and key names. The adapter reassembles
K's returned pieces. The boundary driver compares all five writers
on tiny page sizes and crosses the production threshold with a
multibyte field. These tests do not allocate a 4 GiB field.

The row directory still uses u32 words. Plan reads, face parsing,
content-based projections and canonical hashing still require contiguous
v1 loans. Larger inputs on those paths can exhaust the binding, and
unexpected binding errors can still panic. NOTES.md describes the
remaining shared representation and streaming work. No coverage or
performance claim extends beyond the verified range.
