# Session transport at compiler 3214567e

The independent audit found five gaps. AUDIT-RESPONSE.md covers each
change and its regression checks. Coverage is unchanged.
The directory source was already complete at rung 2. Client remains
partial at rung 2. The five original Rust test files remain replayed.

| Highest rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 0 | 0 | 0 | |
| 1 | 0 | 0 | |
| 2 | 7 | 1,953 | 72 complete, 180 partial and 1,701 replayed |
| 3 | 0 | 0 | Unfiltered package fails |
| 4 | 0 | 0 | Reserved for the coordinator |

## Ownership

**client.rs** imports shared/client_log.lsrk. K selects the page before
writing, carries its byte count through publication and looks up each
ordinal in the captured prefix. Each page retains its own K arenas of
typed error rows and message bytes. The adapter lends the directory
storage and supplies opaque owner handles at K's request. The log can
span multiple u32 byte arenas. A single message or checkpoint must fit
a u32 slice. The wide boundary test uses descriptors, without allocating
4 GiB. See research.md for the exact cases.

K host_receive now controls byte consumption, read retries and reply
size failures. The stream pair, buffered reader, RefCell, API send,
serde_json materialization of the Reply, Engine
payload conversion and Debug spelling of unexpected Answer values
remain in Rust. The native generated binding needs a Send assertion
for exclusive thread transfer. NOTES.md describes the missing foreign
projection. The separate owner build keeps the executable shared
imports in the ordinary native and wasm32 graph.

**directories.rs** imports shared/root_choice.lsrk. The K scanner
retains independent component cursors, and the shared choice issues
one ticket on a lexical miss. K checks the completion and returns the
terminal contained bit. A failed operation consumes the ticket. Rust
supplies Unix operations and PathBuf conversions. The two-argument
ses_under_root remains available to origin.

## Checks

- Native64 and wasm32 each passed Lean verification with 114 approved
  sites and 63 residuals. The three Laser arms and wasm32 passed the
  113 portable checks plus 443 calls captured from 35 original tests.
  A separate replay of all 556 frozen cases used an absent Rust tree.
- The generator compared one million path pairs for eleven entries,
  including paged and single-slice root checks, and 29 filesystem
  cases. A million additional prefix walks and a million InvalidInput
  socket fallbacks matched Rust. Both linked examples matched 51
  exchanges and 31 path rows.
  One million client calls across 15,625 independently attached socket
  pairs produced identical transcripts of 43,256,377 bytes.
- All 64 targeted K faults failed on the focused wasm32 replays.
  The probe detected 37 skipped calls and 37 substituted answers.
  Eight directory entry checks rejected all 18 Rust substitutions.
  The installed test also rejects the original Rust module. The
  generated comparison rejects the audit's E4 mutation.
- Three samples rejected 115 of 120 mutations with zero timeouts.
  Each kmutate invocation returned 1 for the equivalent survivors.
  mutation-survivors.tsv explains the five. oracle/sweeps.json records
  the inputs, toolchain, generated tests and result hashes.
- The host milliseconds test passed on all three Laser arms. The
  reply framing probe matched Rust on ten short reads and three
  boundary cases, including the error and unread bytes.
- Stock and linked runs each passed 35 enabled assigned cases and the
  separately invoked browser lease. All four lease cases also passed
  with the K registry. The real dependent exact-session-host-engine
  passed 14 of 14 on each build.
- The nine benchmark pairs of 8,192 absent socket names had a median
  paired difference of -4.81% for K. Peak RSS was 1,572,864 bytes for
  each process. The shared machine gave noisy timings.
- Repository checks passed 22 budget tests, issue formatting and
  2,371 references in 337 LLP documents.

## Integration limits

The default check exited 0 on Linux x86-64 in an isolated source copy
with an empty Cargo target. All recorded source checksums were unchanged
afterward. macOS was not run. Rung 3 remains blocked. Stock and linked exact-session each passed
432, failed 11 and ignored 73. Both Cargo commands exited 101. The same
names failed on both builds. They cover two selection cases, the
hostless test count, a termination fixture, the named host walk, notes
CLI, a missing module-failed node and four record CLI assertions.
All are outside the seven assigned files. evidence.json retains both
sets of diagnostics. These failures block rung 3.

At 89f75aab7a the full session joined target failed on conflicting ses_host_complete
and st_declared names in other groups. Its k-only target passed all
46 shared cases then stopped at the missing selection renderer. A
separate nine-group scratch build including origin verified on both
targets with 4,067 approved and 2,677 residual sites. A replay of the
eight groups with registered renderers and the shared suite passed
1,893 cases on each of the four targets. NOTES.md lists those groups
and the additional staging required by the lead's isolated runner.
