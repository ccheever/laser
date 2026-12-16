# Text engine bidi group

All three assigned Rust files are complete at rung 3. They contain
1,882 physical lines. Rungs 0, 1, 2 and 4 have zero files and zero
lines. There are no assigned Rust test files and no partial or untouched
rows. Each path occurs once in the Exact3 coverage tables.

| Path in text/engine | Lines | K owns |
| --- | ---: | --- |
| src/bidi.rs | 1,014 | Classification, paragraph storage, checkpoints, controls, explicit and implicit levels, scheduling, line policy and ordering |
| src/bidi/sequence.rs | 171 | Run links, collection, weak and neutral resolution, scatter and scratch storage |
| src/linebreak/css.rs | 697 | Policy, tokens, word requests, both histories, UTF-8 projection, tailoring and restored offsets |

The adapter lends input, drives suspension, invokes the external provider
and reconstructs typed results. No implementation delegates back to a
stock Rust body. The comparison build alone links the reference modules.
The pinned Rust checkout and shared engine files are unchanged.

## Verification

The full check used a clean git archive at e4ae57cabd with Laser
3214567e, Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64. Generated
evidence and Cargo outputs go to scratch. The group retains a snapshot
in evidence.json. All three parent base files matched published snapshot
007 byte for byte. The K-only build at ee9c50af81 with RUST_TREE unset
verified and built both targets and compiled both native owners.
Its engine and two owner sources matched the full build byte for byte.

| Checked by the group | Result |
| --- | --- |
| Portable Lean verification | 872 approved and 526 residual on each of native64 and wasm32 |
| Native owner verification | Direction 910 approved and 534 residual, CSS 971 and 539 |
| Fresh Rust recordings | 5,895 answers in eight sets matched the committed bytes |
| Replay | 133 passed on each of optimized native, checked native, Pilot and Wasm |
| Targeted mutations | 90 refused, plus the bounded one-word nontermination control |
| Stock and staged suites | 81 engine tests passed, seven initially ignored, three more passed in release, three balance tests passed |
| Required successful native returns | All 40 observed during integration |
| Native probes | 1,438 direction and 189 CSS cases, 32 cancellations, four additional tests and a low-memory order test |
| Rust comparisons | One million inputs each for resolve, resume, line, line_with_base, tailored, css_breaks and for_flow |
| Malformed UTF-8 | One million refusals at each of four byte entry points |
| Wide inputs | 4,294,967,296 bytes through one compact ASCII job, plus Rust comparisons across loan boundaries and large visual origins |
| Adapter controls | All 43 skips, 43 substituted errors and 43 wrong successful results detected. The check rejected 43 scripted substitutions and two answers calculated directly in Rust. |

The [audit response](AUDIT-RESPONSE.md) in the group directory describes
F1, F2, F3, the CSS threshold, wide fields and the stale sweep manifests.
The 400 new samples on ten changed files produced 346 initial refusals,
51 survivors and three timeouts. Added tests cover 45 survivors and all
three timeouts. The other six edits have equivalence explanations in
mutation-survivors.tsv. The unchanged projection file has a historical
five-fault sample and four current targeted mutations.

The separate nine-group join had 1,493 symbols with 1,776 approvals
and 1,100 residual checks on each target. Stock and staged builds passed
81 engine, 3 balance and 12 typeset tests. This used the parent build
and suite functions directly. The parent inventory assertion still
requires the lead's correction described below.

## Cost and remaining limits

The 256-paragraph benchmark measured a median of 42.73 ms through K
against 20.29 ms for Rust. Maximum process RSS was 2,719,744 and
2,605,056 bytes respectively. See bench.json and research.md for the
repeat control and the limits of this workload.

* Byte loans and absolute visual offsets can cross 2^32. A single
  native arena still holds at most 2,147,483,647 rows. Larger mixed
  paragraphs, individual visual lines, provider word lists or projected
  Flow tables need wider shared indexing and paged random access.
  Flow also uses the parent's u32 cell and source fields. The compact
  ASCII probe reused one buffer. It does not establish support for
  arbitrary 4 GiB mixed text.
* The parent inventory counts an extra field after the final newline.
  The three coverage rows use wc -l as requested. NOTES.md gives the
  lead the correction. The full parent ledger check remains blocked.
* Four full Unicode tests require EXACT_UCD_DIR, which was unavailable.
  The bundled fixtures ran. This rerun did not cover Linux.
* The repository gate exceeded its 60-second budget. All four components
  passed separately, including 22 budget tests and a reference check of
  337 documents and 2,475 references with no errors or unchecked items.

See BLOCKERS.md for the exact failures, the compiler reproducer and the
request for wider storage. No assigned file remains to port.
