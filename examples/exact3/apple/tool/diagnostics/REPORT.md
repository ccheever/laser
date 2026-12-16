# Apple tool diagnostics

All six files of this group are at rung 2, on Exact3 fa6a2bcc, compiler
3214567e (update 7) and rustc 1.100.1, on macOS 27.0.1 arm64.
`./check.sh` printed `All stages hold.` and exited 0. This round answers
the second audit, which was REFUTED; AUDIT-RESPONSE.md covers each
point. Two source rows are now `partial`: Rust answers three oversized
inputs that K refuses with a value.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 1,229 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The six rows at rung 2:

| Row | Lines | Status |
| --- | ---: | --- |
| main.rs | 282 | complete |
| lib.rs | 299 | partial |
| failure.rs | 169 | partial |
| failure_tests.rs, lib_tests.rs, main_tests.rs | 479 | replayed |

The remainder of the partial rows is named in README.md (Limits) and in
each row. Every item comes from the u32 tape of the tuple reader (four
cells per byte):

- a qualification envelope above 1,073,741,822 bytes;
- a diagnostic message above that size;
- an envelope whose text or tuple exceeds it.

Each gets a K refusal value, and each has a test on both sides. These
answer as Rust does at any size:

- child output, read in pieces;
- artifacts, hashed in pieces (checked to 2^32+1 bytes);
- `Failure` construction and display.

## Checks in this run (evidence.json)

- **Vendored copies:** cli/op re-vendored. All op files equal their
  owner, and all base files equal snapshot 007.
- **Release build with Lean:** 1,863 of 2,834 sites approved, 971
  checked at run time.
- **Three-arm replay** (native -O3, ASan/UBSan, Pilot): 962 of 962.
- **Wasm with Lean:** 4,664 of 6,215 sites approved; 962 of 962
  replayed.
- **Generated:** 17 checks of 1,000,000 inputs, all matched, including
  the streamed SHA-256 against sha2.
- **Targeted controls:** 35, each failing at least one assertion. Codec
  controls: 93 failing assertions. Decoder control: 372 of 390 refused.
- **Integration with K overlaid:**
  - failure and lib tests: 9 passed;
  - `--bin`: 4 passed;
  - exact-session-ios: 26 passed;
  - exact-macos: 128 passed, 77 ignored;
  - full Apple library: 424 passed, 1 failed (the same failure as on
    unmodified Rust), 43 ignored.
- **Command line:** stdout, stderr and exit codes, 34 of 34.
- **Full-size cases:** 14 of 14. The 1.5 GB capture and the 2^32+1-byte
  artifact match Rust. The envelope one byte over its limit is refused
  as stated.
- **R9:**
  - Trace: 12 tests reach their K entries, and 2 audit seeds are refused.
  - K exports disabled one at a time: 27 of 27 refused.
  - Adapter entries given their unmodified Rust body: 28 of 32 refused;
    the other 4 have bodies identical to Rust's and only delegate.
- **Label plans:** 6 of 6 on three arms. The joined graph approved 7,772
  of 12,484 sites.
- **kmutate seed 1:** 596 of 596 faults refused (2 by the timeout),
  recorded per file with identity hashes in `mutation-record.tsv`.

This run did not repeat the following. Their records are from compiler
91ed8193:

- the 66-target Cargo integration sweep (integration.json);
- the unfiltered iOS library run (ios-library.json);
- the timing pairs (oracle/pairs.csv).

## Blockers

- **Rung 3 waits on other groups.**
  `ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`
  fails on unmodified Rust and on the overlay alike: `Swift has 23066
  lines, ceiling 23000; reduce its source`. The Swift sources and the
  ratchet belong to other groups.
- **The remaining limits on lib.rs and failure.rs** need a streaming
  JSON reader, and envelope text kept in Rust storage as segments. That
  is K library work, not a compiler limit.
- **macOS 27 host:**
  - Homebrew LLVM 21's ASan runtime deadlocks at start, so the check
    compiles the sanitizer arm with `/usr/bin/clang` after a probe.
  - Homebrew clang's config selects an SDK its lld cannot read, so the
    native arms use the 26.5 SDK.
  - The archive digest records that SDK (`archive_sdk` in evidence).
- **Not testable here:** Windows build-host enforcement, the
  qualification that needs a live simulator, and a successful live TERM.
