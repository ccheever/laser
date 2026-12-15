# Collection audit response

The reviewer reproduced the counts and found no different answer on
the inputs tried. The findings concerned what the checks could detect.
The changes are in the oracle, tests and evidence. The K implementation
and the ordinary Rust adapter are unchanged.

## G1. Discarded results and skipped bindings

The original check could accept a direct ABI test as proof that an
adapter used a result. It could also miss a Rust fallback after a
successful K call.

[Paired tests](oracle/results.rs) now call the private methods on the
same inputs in scratch copies of the reference and replacement.
[The harness](oracle/results.py) checks their normal observations, then
changes a single successful reply in the generated binding and repeats
only the corresponding method test. It requires a substitution marker,
a successful test process and the exact changed observation. A panic
cannot satisfy this control. The test bodies have no access to the
expected substitution through their arguments.

| Adapter path | Observation varied |
| --- | --- |
| Cover::decode | Generation, loaded state and refusal |
| records::decode_head | Sequence, epoch, counter, presence of the operation and refusal |
| Change::cut | Length of the returned prefix |
| Spans::intersects | Boolean answer |
| Writes::forget_mark | Entry count in the published Store batch if the removal is suppressed |

All eleven substitutions are under `rungs.3.typed_results`. To verify
the control, I replaced the two decoder bodies in a scratch copy with
their original Rust bodies after the K calls. C7 failed with
`col_cover_read, result discarded`. Replacing only the origin decoder
failed with `col_origin_decode, result discarded`. C9 removed the cover
call and failed with `col_cover_read, binding bypassed`. Direct ABI tests
cannot satisfy these assertions.

## G2. Probe row IDs

[The replay](oracle/requests.lsrk) now checks the largest non-overflowing
input and its successor for the first multiplication, the addition and
the multiplication by 7,919. The expected residues use the low 64 bits
before the final reduction. These inputs extend beyond the bounded CLI
schedule. They exercise K's wrapping contract and the release Rust
arithmetic. Debug Rust would panic on the overflowing inputs.
The default gate also changes the wrapping operators to checked ones.
That variant traps in `test_col_id_wrap`.

## G3. Pinned witnesses and supplemental paths

The original direct-binding report stays visible under
`rungs.3.early_returns`. Its 31 supplemental witnesses describe the
boundary seen from Rust. A call from K to K bypasses that boundary.

[An additional pass](oracle/indirect.py) builds a temporary copy of the
emitted module with an entry hook. It records the test thread on first
entry, then reruns that exact pinned test with a contract trap at just
that entry. Both the marker and a failing process are required. This
covers 27 of the 31 functions, including the cover, paged, shape and
primary readers and the probe row calculation. The normal Rust suites
run first against the original compiler archive. The additional pass
does not change the compiler, the checked-in K or the pinned tests.

The new `rungs.3.adapter_paths` check accounts for every export. It
rejects a missing pinned witness outside the named exceptions, even
when the direct ABI case passes.

| Evidence | Distinct exports |
| --- | ---: |
| Direct calls from pinned tests | 332 |
| Internal calls with a pinned failure witness | 27 |
| Paired supplemental paths | 4 |
| CLI help invocation | 1 |
| Total | 364 |

The four supplemental paths are `col_change_cut`, `spans_intersects`,
`writes_forget` and `col_origin_confirm`. No enabled pinned test was
found for these entries. The first three now have the typed tests
above. [Confirmation](oracle/confirmation.rs) compares acceptance and
refusal on two real engines, one stock and one adapted. The CLI witness
is `col_probe_launch`. These five paths are excluded from the 359
pinned witnesses. The 11 successful-reply controls cover the five
methods listed under G1. The other negative controls establish call
dependence by injecting an error.

## Trailing records and decoded fields

[The Rust fixture generator](oracle/private.rs) adds eight extended
origin heads and one paged record with a trailing byte. Short, exact
and overlong lengths are now in the 5,700 fixed vectors. The
`origin_len` and `paged_trail` mutations fail fixed replay. Both are
permanent negative controls alongside the checked ID calculation.

[The generated comparisons](oracle/generate_private.rs) check the
origin sequence and optional operation fields directly. They also
compare both borrowed names and the digest using the offsets returned
by K, as well as the sequence, offsets and re-encoded bytes. Each
decoder receives one million generated cases.

## Additional mutations

I ran kmutate on all 29 implementation files with seed 2 and 20 faults
per file. The [sample](oracle/sample-audit.tsv) records 580 changes,
including the initial disposition and the result after adding cases.
The original seed 1 sample remains in [sampled.tsv](oracle/sampled.tsv).
The declaration-only types file has no implementation to mutate.

The second sample initially had 518 refusals, 61 survivors and one
timeout. New tests rejected 52 survivors and the timeout. The nine
remaining equivalent changes are explained by file and line in
[the register](mutation-survivors.tsv). The count includes two already
documented changes in space.lsrk. The test additions cover allocation
failures, exact buffer sizes, open edges, invalid cursors, short reads,
stale output slots, restart state, overflow and malformed records.

Two closed-upper-bound mutations could spin on spare index capacity.
The buffer search hit the timeout. I stopped the duplicate stalled
ticket run after a fresh ticket sample with an empty index rejected
the change. The sample uses that completed ticket run. Both minimal
cases now force the invalid first read out of bounds before the larger
trace can stall. The normal versions pass. Both mutations are also in
the default gate. A repeat from the archive rejected all 40 changes
across buffers and tickets with no timeouts.

## Scope and reproduction

Run `./check.sh build` without a Rust tree, then `./check.sh` with the
pinned Rust tree and offline registry. Run
`COL_SEED=2 COL_FAULTS=20 ./check.sh audit` to repeat the second sample.
[The README](README.md) lists the tool and environment settings.
All five vendored base files match snapshot 006. The table still has
24 complete source rows and 78 replayed test and fixture rows at native
rung 3. The row notes identify the separate adapter checks. There is
no new independent review claim. The two previously reported ignored
release failures also reproduce on the Rust reference.

The final clean check used the installed compiler and Lean checker
at `91ed8193` (update 5), which superseded the pin in the review.
The enabled suites passed all 668 instances. The main replay passed
189 native tests across three arms and 188 Wasm exports. The default
gate rejected 650 seeded changes. All 45,420 files in the archive
retained their original hashes. The two ignored failures reproduced
on both sides again. See [the full evidence](evidence.json) and
[the release comparison](oracle/release-check.json).
