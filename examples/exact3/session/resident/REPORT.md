# Resident session port

The resident actor is partial. The five assigned files total 3,698
Rust lines. No source file is complete and no Rust test file has a
full input replay. The table follows the session plan, which counts
the audit regressions as tests.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 4 | 2,206 | Test files without full replay |
| 1 | 1 | 1,492 | Partial state.rs |
| 2 | 0 | 0 | Only projected behavior has differential evidence |
| 3 | 0 | 0 | The full integration gate is red |
| 4 | 0 | 0 | Coordinator review only |

## Checks

- The stock harness matched all 131 committed vectors. The 161 tests
  passed on native O3, ASan and UBSan, Pilot and wasm32, both alone
  and in the eight-group session assembly. All 49 shared record
  round trips passed. Standalone Lean approved 85 sites and retained
  99 checks per target. The join had 3,466 and 2,357 respectively.
- All 40 targeted wasm mutations and all 28 binding bypasses were
  rejected. The eight automatic sweeps refused 316 of 319 changes.
  Three equivalent survivors have explanations in mutation-survivors.tsv.
- Seven pairs of 10,000 4 KiB journal continuations matched bit for
  bit. The median was 157.90 ms in Rust and 129.77 ms in K. Neither
  digest loop allocates on the heap. This baseline excludes engine
  storage and adapter allocations.
- The repository check passed all 22 cap tests, issue format and
  reference checks.

## Integration

The unmodified stock suite reported 427 passed, 16 failed and 76
ignored. All 14 tests of exact-session-host-engine passed. The
isolated web fixture failed before the edit because playwright-core
was unavailable. See BLOCKERS.md for its output and the discarded
overlapping build. The final comparison uses one Cargo workspace
and runs both controls sequentially.

The linked suite also reported 427 passed, 16 failed and 76 ignored.
The failed names match exactly. The linked dependent reported 14
passed and no failures. Both session Cargo commands exited 101 and
both dependent commands exited 0. The parent counts exclude filtered
libtest children. All 47 assigned outcomes match between runs.

| Assigned Rust test file | Passed | Failed | Ignored |
|---|---:|---:|---:|
| state_tests.rs | 31 | 0 | 0 |
| state_tests/audit_regressions.rs | 5 | 0 | 0 |
| tests/fixtures.rs | 7 | 1 | 1 |
| tests/notes_slice.rs | 2 | 0 | 0 |

The final evidence was collected in stages. The proof and the
integration driver used the same scratch copy after the oracle test
source was restored. The linked run used the exact 28 bindings checked
by the probe driver. The normal entry point runs those same stages
in sequence and returns a failure for the red suite. See
evidence.json for commands, test names and failure output.

## What blocks the remaining work

1. History and selection are absent at 03cc742837. Their Rust modules
   read or change the actor's private storage. Until they use one K
   owner, state.rs cannot dispose of its Rust copy. The actor and audit
   tests need the complete history, board, source and replay operations.
2. The typed engine, capability, event and reply pools and canonical
   digest images are still supplied by Rust. K takes projections.
   The socket and reorder tests need a complete request and replay
   driver to exercise every input through K.
3. The pinned diagnostic fixture lacks the final bounded-list example
   now emitted for verify.incomplete. Both explicit web runs failed
   at launch without playwright-core. The assignment forbids installs
   and changes to the reference.
4. The other 15 unfiltered failures include five web host tests, two
   compiled selection tests, the hostless notes count, hosts_cli,
   notes_cli, the origin launcher and four record expectations. They
   already fail on the stock tree. This prevents a passing integration
   run independently of the remaining Rust ownership.

The next integration requires the interfaces in NOTES.md, shared payload
ownership, and a passing stock baseline. No compiler change was made.
The compiler limitations in BLOCKERS.md have local K workarounds.
