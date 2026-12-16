# Apple account origin audit response

The independent audit of 74a884c05 confirmed six partial source files
at rung 2. [Coverage](coverage.csv) retains those ratings. Every change
below is experimental. The runtime tests, fresh mutation outcomes and
host identity are recorded in [evidence.json](evidence.json).

## F1. Calling K and discarding its result

The [portable probe](oracle/probe.py) compiles the same five adapter
paths twice. It links the production K archive, then a second Lean-checked
archive whose answers change for the same inputs. The observed outputs
must follow both answers. The test inspects returned bytes and status,
so executing a K call and ignoring it cannot satisfy the comparison.

| Path | Stock output | Changed K output |
|---|---|---|
| Lossy bytes 61 ff | a followed by U+FFFD | a? |
| View bytes 61 ff | UTF-8 error at byte 1 with the supply UTF-8 suffix | Same error with a probe suffix |
| Sheet ending 0 | Callback | Cancelled |
| Transport status −2 | Timeout | Refused |
| Invalid response headers | Full carrier diagnostic | probe |

The third build wraps the adapter in scratch, executes it and substitutes
Rust's answers for lossy and view text as in B1. Both substitutions must
fail the changed-output comparison. Run `./check.sh probe`. The Apple
ABI uses the very same [completion code](oracle/adapter/completion.rs).
The original joint bypass and individual marker omission checks remain.
The paired-output check covers these five paths only.

## F2. Large input panics

I added [the three inputs](oracle/large.rs) first and observed
`called Result::unwrap() on an Err value: OverflowTrap` in all three
adapters. Run `./check.sh large` on a 64-bit host. The default check
also runs these cases in separate processes.

| Case | Change | Required result |
|---|---|---|
| 1,500,000,000 ASCII bytes | Lend at most one MiB per input chunk and three times that chunk for output | Exact Rust string |
| 2³² + 16 ASCII bytes | Use the same K scalar boundary logic with u64 base offsets | Valid string, then exact refusal after inserting ff at index 4,294,967,299 |
| One 239,000,000-byte scope | Grow slot arrays on demand. Size URL scratch from four URL fields. Validate borrowed scopes directly in K | Same six fields, one identical scope and matching implicit access grant |

The large record harness fails if that fixture takes the wider Rust path.
K also checks scope ordering against the packed OAuth representation in
replay, including simultaneous bad scope and secret. The adapter retains
the stock Rust header and record functions for loans outside the ABI.
The [README](README.md) gives the precise routing conditions. All three
reported failures exercise K. Very wide record and header handling
remains partial, as do cache and flight storage that must fit a u32 loan.

## F3. Grant refusal and other mutation coverage

The added `.x` record failed on the app=false mutant in optimized native,
ASan/UBSan and Pilot before the fix to the test set was committed.
Its reference response includes the exact grant and full repair text.
The generator also supplies accepted x and x.y names and names of
lengths 64 and 65. M9 now runs as a separate full-replay mutation.
The OAuth query probe rejects treating distinct equal-length keys as
duplicates. Both Unicode and punycode host vectors execute the nested
IDNA path. That first exposed a debug Wasm stack fault. Smaller local
test workspaces now accommodate the vendor normalization stack.
Both debug and release Wasm run in the default check.

The other audit mutations had already failed replay. The relevant tests
remain in [vectors](oracle/vectors.rs) and the private test modules.

| Mutants | Checks |
|---|---|
| M1, M2, M6, M8, M9, M12 | Global controls, field controls, scope separator, exact refusal text, grant eligibility and empty grant |
| M3, M4, M14 | Clock arithmetic and wake matrix in oracle/view.lsrk |
| M5 | Header span ending exactly at the end of the input |
| M7 | Malformed UTF-8 byte offsets from the unmodified view |
| M10, M13 | Key equality and shifted offsets after deletion in oracle/startup.lsrk |
| M11 | HTTP success at status 200 in oracle/private.lsrk |

The inbox debt operations now wrap like Rust atomic arithmetic. The test
exercises underflow, drain and overflow independently of balanced caller
behavior. Rust still supplies the checked Instant difference. K converts
the duration to nanoseconds with explicit wrapping, including the boundary
at 2⁶⁴, and selects the idle sentinel.

## F4. Fresh mutation evidence

The normal check launches kmutate for each implementation with seed 417,
two workers and up to 40 sites per file. Each mutated copy runs
[focused.py](oracle/focused.py) against its committed Rust vectors and
private checks on all three native test arms. The runner removes old
TSVs, checks the seeded and refused totals and requires no timeouts.
It regenerates [the rows](oracle/kmutate.tsv) and hashes, then matches
every surviving edit to [its explanation](mutation-survivors.tsv).
This is sampling. A newly found missing output-space check is covered
by the exact-fit and one-byte-short final scope test.

## F5. Host-dependent coverage and portability

The check takes the reference tree and tool paths from the environment.
Run `./check.sh build` or `./check.sh replay` without RUST_TREE. The
same joined K source is used on both hosts. The vendor check compares
each base file with snapshot 006 and verifies the other source copies.
The stale-base list contained no match.

The audit's Linux run passed 40 Rust tests. The three Apple-only FFI
tests require macOS. Other hosts record the Apple vector replay and the
Swift skip and can run the five portable adapter checks. The Swift tests
provide doubles and do not establish a downstream runtime invocation.
There is no Cargo dependent at the pin. Neither the audit nor this pass
establishes rung 3 or adoption.
