# Apple tool selection

All three assigned source files have K implementations. The selection
group inherited a working port. This branch added exact worker stderr
sizing and retry behavior in K, reduced adapter workspace growth,
checked the public interface and refreshed the differential and
integration evidence. There are no shared layout or compiler requests.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0, untouched tests | 2 | 1,799 |
| 1 | 0 | 0 |
| 2, complete sources | 3 | 1,786 |
| 2, replayed tests | 6 | 1,050 |
| 3 or 4 | 0 | 0 |
| Total | 11 | 4,635 |

Rung 2 totals 9 files and 2,836 lines. No coverage outside the group
is claimed. The adapter and oracle are excluded. K owns decisions,
scratch state, byte parsing, refusal order and retry protocols. Rust
projects borrowed inputs, lends storage, performs filesystem and
process requests, and returns Rust values to the original callers.

## Results

On compiler 3214567e and Exact3 fa6a2bcc, 4,988 fresh Rust records
matched the saved input and output stream byte for byte. With six
private checks, 4,994 passed on each native arm and in Wasm. Lean
approved 6,187 native sites with 3,983 residual and 93,907 Wasm test
sites with 28,417 residual. All ten base inputs match snapshot 007.

One million cases each covered typed plans, link plans, registries,
roles, composed roster replies and stderr payloads. Additional sets
covered 2,197 perturbed rosters, 4,608 row combinations and six SVG
limits. The optimized image_roots baseline over 21 pairs measured
1,024,875 ns Rust and 3,057,917 ns K per 20,000 calls. Median paired
increase was 199.76%. Host allocations went from 15,000 calls and
1,280,000 bytes to 10,000 calls and 720,000 bytes. No peak-memory
claim. Raw samples are in oracle/pairs.csv.

The nine focused query faults were detected against 392 applicable
records. One kmutate fault per K file gave 49 comparison failures and
one syntax refusal. An additional compilable glyph change failed
comparison. The detailed drawing run rejected 186 of 186 with no
timeout on 171 applicable traces. These sets overlap. The original nine
whole-library seed builds and exhaustive split-archive sweep were
not rerun across the entire tree. The earlier evidence is retained separately.

The standalone adapter bypassed 71 direct bodies in selection.rs, five
through helpers and eight folded into callers. Six accessors or callers
and an inline test stayed in Rust. The probe observed 67,730 calls and
rejected all 111 independent bypasses. Two exported helpers are called
only from K. All eight assigned Rust test files retained their hashes.

The two selection filters each passed 73 tests including 69 within
selection and four captured-input tests. Six were ignored. The clock
binary ignored all three cases. Explicit ignored suspension failed
on both sides. The Apple library passed 423 on each side with the same
Swift source-limit failure, 43 ignored and the PID 1 case excluded.
The K-linked exact-macos dependent passed 128 across 14 suites, with
77 ignored. See BLOCKERS.md for initial failures and host constraints.

The receipt combines stages of ./check.sh verify run separately using
the same work directory. Its stock-to-linked comparison is red on the
initial dependent discrepancy. The unchanged repository gate passed
after two timeouts. Rung 3 remains blocked by the stock failure and
the excluded signal test. Archive, Linux linker and simulator cases
keep selection_tests.rs and clock_selection.rs below whole-file replay.

A fresh independent stock build passed the same 128 dependent tests
with the same names and outcomes. This result is recorded beside the
initial failure. The exact first-run comparison still rejects the
difference. The next work belongs to the upstream Swift, registry,
archive and platform owners. No lane-local production item remains.

After merging aa4e82d684 the unchanged npm gate passed again in 40.25
seconds with 22 cap tests and 2,371 checked references. All 301 receipt
input hashes, three prior host receipts and 11 source line counts match.
