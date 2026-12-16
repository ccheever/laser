# Session transport at compiler 3214567e

Seven assigned files and 1,953 Rust lines have differential evidence.
The directory source is complete at rung 2. Client storage moved into
K, with a foreign API boundary and a size limit still open.

| Highest rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 0 | 0 | 0 | |
| 1 | 0 | 0 | |
| 2 | 7 | 1,953 | 72 complete, 180 partial and 1,701 replayed |
| 3 | 0 | 0 | Unfiltered package fails |
| 4 | 0 | 0 | Reserved for the coordinator |

## Ownership

**directories.rs** moved from partial to complete. K normalizes Unix
absolute names, handles dots and repeated slashes across pages, sizes
output, hashes in chunks, compares components and chooses when to
retry at the canonical root. K directs exclusive creation, write and
cleanup. Rust supplies current_dir, temp_dir, canonicalize, OpenOptions,
write_all, file release, OS error values and PathBuf conversions.

**client.rs** remains partial. One persistent K owner holds the request
and line descriptors, checkpoint arena, typed diagnostic rows and
message bytes. K also owns growth, rollback, release and reply
selection. The adapter retains the UnixStream pair, BufReader, RefCell
and foreign Engine and session API projections. The generated owner
binding has a separate handwritten Send assertion for exclusive
thread transfer. Rust still provides the Debug spelling of an
unexpected Answer and the API wire methods. A single diagnostic
arena has u32 indices. See BLOCKERS.md and the two files in repro/.

## Checks

I ran the entire default check before editing the port and again on
the final implementation. The compiler and Rust pins come from
the environment and tools. Both package runs keep failure diagnostics
in evidence.json. The pre-change evidence is in commit 2e42f2e7bb.

- Native64 and wasm32 passed Lean verification with 104 approved
  sites and 61 residuals each. The baseline had 77 approved and 50
  residuals each. The eight-group scratch assembly verified with
  3,496 of 5,831 sites approved on each target.
- Each of native O3, native ASan/UBSan, Pilot and wasm32 passed the
  108 portable checks plus 443 captured calls. All 551 frozen checks
  also ran with an absent Rust source path.
- The optimized directory generator compared one million inputs
  across ten operations and 29 filesystem cases. The client generator
  compared 43,256,377 bytes of transcript for a million calls over
  15,625 independently attached socket pairs. Both builds matched 51
  scripted exchanges and 31 path rows.
- The check rejected 52 targeted K mutations and detected 29 skipped
  bindings or owner methods. Three new default sweeps rejected 116
  of 120 edits. Each sweep exited 1. The four equivalent survivors
  have explanations in mutation-survivors.tsv and the samples are
  pinned in oracle/sweeps.json.
- Each build passed the 35 enabled cases across the five assigned
  targets and the separately invoked browser lease. A supplementary
  run covered all four lease cases with a K registry in the test
  process. The real dependent exact-session-host-engine passed 14
  of 14 on each build.
- The nine paired samples of 8,192 absent socket lookups gave a
  median paired difference of -2.10% for K. Each process peaked at
  1,572,864 bytes. This sample covers only socket naming.

Repository checks passed all 22 budget tests, issue formatting and
2,305 references across 337 LLP documents. The five Rust test files
matched the pinned originals byte for byte. The recorded counts and
failures were checked against the Cargo logs, and the portable results
and digest matched the independent differential run.

## Rung 3 remains blocked

Stock and linked exact-session each passed 432 cases, failed 11 and
ignored 73. Both Cargo commands exited 101. The default check returned
1 after recording both sets of failures. The same names failed before
and after the port changes. They affect the two selection cases, the
hostless test count, a termination fixture, the named host walk, notes
CLI, the missing module-failed node and four record CLI assertions.
All are outside the seven assigned files. No tests were relaxed.

The next integration step is to repeat the unfiltered comparison
when the stock failures are addressed at a new pin. NOTES.md records
the joined renderer and foreign Answer projection needed from the lead.
