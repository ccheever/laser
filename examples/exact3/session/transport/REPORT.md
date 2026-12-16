# Session transport at compiler 3214567e

Both published interfaces have real callers. No status changed.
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
writing, publishes only after a successful append and looks up each
ordinal in the captured prefix. Each page retains its own K arenas of
typed error rows and message bytes. The adapter lends the directory
storage and supplies opaque owner handles at K's request. The log can
span multiple u32 byte arenas. A single message or checkpoint must fit
a u32 slice. The wide boundary test uses descriptors, without allocating
4 GiB. See research.md for the exact cases.

The stream pair, buffered reader, RefCell, API wire methods, Engine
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
  110 portable checks plus 443 calls captured from 35 original tests.
  A separate replay of all 553 frozen cases used an absent Rust tree.
- The generator compared one million path pairs for eleven entries,
  including paged and single-slice root checks, and 29 filesystem
  cases. Both linked examples matched 51 exchanges and 31 path rows.
  One million client calls across 15,625 independently attached socket
  pairs produced identical transcripts of 43,256,377 bytes.
- The runner rejected 62 targeted K mutations. The binding probe
  detected all 35 skipped calls and all 35 replaced answers.
  The two edited K files each rejected 38 of 40 sampled changes with
  zero timeouts. Both sweeps returned 1 for two equivalent survivors
  each. mutation-survivors.tsv records each reason. The absolute.lsrk
  sample from the same compiler pin is unchanged.
- Stock and linked runs each passed 35 enabled assigned cases and the
  separately invoked browser lease. All four lease cases also passed
  with the K registry. The real dependent exact-session-host-engine
  passed 14 of 14 on each build.
- The nine benchmark pairs of 8,192 absent socket names had a median
  paired difference of -3.58% for K. Peak RSS was 1,572,864 bytes in
  Rust and 2,359,296 in K. The shared machine gave noisy timings.
- Repository checks passed 22 budget tests, issue formatting and
  2,371 references in 337 LLP documents.

## Integration limits

The default check exited 1. Stock and linked exact-session each passed
432, failed 11 and ignored 73. Both Cargo commands exited 101. The same
names failed on both builds. They cover two selection cases, the
hostless test count, a termination fixture, the named host walk, notes
CLI, a missing module-failed node and four record CLI assertions.
All are outside the seven assigned files. evidence.json retains both
sets of diagnostics. These failures block rung 3.

The full session joined target fails on conflicting ses_host_complete
and st_declared names in other groups. Its k-only target passes all
46 shared cases then stops at the missing selection renderer. A
separate nine-group scratch build including origin verified on both
targets with 4,067 approved and 2,677 residual sites. A replay of the
eight groups with registered renderers and the shared suite passed
1,890 cases on each of the four targets. NOTES.md lists those groups
and the additional staging required by the lead's isolated runner.
