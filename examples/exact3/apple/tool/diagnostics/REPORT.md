# Apple tool diagnostics

All six files of this group are at rung 2. The pins were Exact3
fa6a2bcc, compiler 3214567e (update 7) and rustc 1.100.1, on macOS
27.0.1 arm64. `./check.sh` printed `All stages hold.` and exited 0.
Rung 3 is not claimed, because one test of the full Apple library also
fails on the unmodified Rust (see Blockers). This round answers the
audit; AUDIT-RESPONSE.md lists each finding, the fix and the check that
covers it.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 1,229 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The three source rows (failure.rs, lib.rs, main.rs, 750 lines) are
complete. The three test rows (479 lines) are replayed. K owns:

- failure construction and rendering;
- command parsing, dispatch, receipt and output order;
- process and file requests and artifact metadata;
- simulator JSON and diagnostic validation;
- child output: pieces, lossy decoding, trimming and the kill(1)
  refusal scan.

Rust lends public values, copies bytes in the order K names, runs the
requested OS operations, and calls other groups' owners.

Two limits are disclosed, in README.md (Limits) and in the lib.rs row.
K returns a refusal value for each:

- an artifact above 4,294,967,295 bytes;
- a qualification envelope above 1,073,741,822 bytes.

Child output has no limit. 1.5 GB is checked against Rust.

## Checks in this run (evidence.json)

- Vendored copies: all base files equal snapshot 006; op and diag equal
  their owners.
- Release build with Lean: 1,835 of 2,780 sites approved, 945 checked
  at run time.
- Three-arm replay (native -O3, ASan/UBSan, Pilot): 950 of 950,
  including 675 Rust reference vectors.
- Wasm with Lean: 4,405 of 5,847 approved; 950 of 950 replayed.
- Generated comparisons: 16 checks of 1,000,000 inputs, all matched.
- Targeted source controls: 33, each failing at least one assertion.
  Codec controls: 93 failing assertions. Decoder control: 390 vectors,
  372 refused.
- Integration with K overlaid:
  - failure and lib tests: 9 passed;
  - `--bin`: 4 passed;
  - exact-session-ios pool and exchange: 26 passed;
  - exact-macos: 128 passed, 77 ignored;
  - full Apple library: 424 passed, 1 failed (shared with Rust), 43
    ignored.
- CLI stdout, stderr and exit code: 34 of 34, including argc 0.
- Full-size limits: 9 of 9 cases.
- Trace: 12 tests reach their K entries; both bypass seeds are refused.
- Label plans: 6 of 6 on three arms. The joined 190-source graph
  approved 6,678 of 10,676 sites.
- Adapter early returns: 25 refused.
- kmutate:
  - seed 1: 596 of 596 refused;
  - seed 2 (`mutation-seed2.tsv`): 591 refused, 2 timed out, 3
    explained in `mutation-survivors.tsv`.

This run did not repeat the following. Their records are from compiler
91ed8193:

- the 66-target Cargo integration sweep (integration.json,
  baseline.json);
- the unfiltered iOS library run (ios-library.json);
- the timing pairs (oracle/pairs.csv).

## Blockers

- `ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`
  fails on the unmodified Rust and on the overlay with `Swift has 23066
  lines, ceiling 23000; reduce its source`. The Swift source and the
  ratchet belong to other groups. Rung 3 waits for them.
- macOS 27 host:
  - Homebrew LLVM 21's ASan runtime deadlocks at start, so the check
    compiles the sanitizer arm with `/usr/bin/clang` after a probe.
  - Its clang config selects an SDK its lld cannot read, so the native
    arms use `CLANG_NO_DEFAULT_CONFIG=1` and the 26.5 SDK.
  - Both are recorded in evidence.json (`host_workaround`) and in the
    lane's BLOCKERS.md, with reproducers.
- Not testable here: Windows build-host enforcement, the qualification
  that needs a live simulator, and a successful live TERM.
