# Third independent audit of members

The reviewer confirmed the nine complete rung 3 rows at 03cc742837
on Linux x86-64. The review found no differing Rust answers. Its 1,215
edge results and 1,200,017 generated cases belong to the reviewer's run.
[Earlier](AUDIT-RESPONSE-1.md) [responses](AUDIT-RESPONSE-2.md) describe
the two previous rounds. This round adds the following checks.

## F1 · What the mutation sweep ran

The earlier cache omitted the compiler and the rest of the joined K.
It could also report old refusals as fresh observations. The new
[record](oracle/record.py) covers the compiler pin, full joined K,
shared and lex input, each implementation file, every vendored file,
tests, compressed vectors, generated replay, replay helpers and the
sweep scripts. Its second digest covers the actual mutation rows.
Any mismatch invalidates the corresponding record. The old format
cannot satisfy the new check.

Every module has new focused tests in this revision. The check runs
kmutate with seed 41 and checks its summary against the written rows.
[Evidence](evidence.json) separates newly observed refusals from
retained ones. A fully retained run reports no observed survivor count.
Run `./check.sh sweep` to bypass all records explicitly. Normal runs
verify the inputs and results before reusing a record. The manifest
and evidence are written under the fresh target, outside the checkout.

## F2 · Four thin boundaries

I applied the four exact edits independently to the joined K. With the
four additional cases, each mutant passed 589 of 591 cases and failed
the following two. The final suite adds more boundaries. The four
mutations are also in [the negative suite](oracle/negative.py).

| Edit | Earlier failing case | Independent case |
|---|---|---|
| A3 changes the folded zero bit pattern by one | number_131 | number_negative_zero_neighbour checks −0 and the smallest negative subnormal, including all 327 bytes |
| A4 treats tag 2 as Use | view_0 | marks_slot_then_sibling checks a child of Use and the next root, in traversal order |
| A6 drops the fetch-kind guard | step_preflight | step_fetch_last_kind checks kind 3 and verifies kind 4 leaves the destination untouched |
| A9 allows call kind 3 | step_preflight | step_call_last_kind checks kind 2 and verifies kinds 3 and 4 leave the destination untouched |

## G1 · Large fields and document limits

The shared document still uses u32 IDs and u32 slice lengths.
CS_NONE reserves the last text result length. A single document cannot
hold 2^32 entries. Oversized structural projections can fail at the
adapter boundary. There is no claim that a larger document fits or
that every architecture can materialize a multi-gigabyte String.

For text crossing the adapter, [K](payload.lsrk) computes the next
window from u64 totals and offsets and the maximum output per input.
[The adapter](oracle/adapter/loans.rs) lends at most 64 KiB of input at a
time and ends loans at UTF-8 boundaries. K decides the diagnostic and
emits its framing. For large fields, the adapter resolves placeholders
in that framing to the original strings. Substituted bytes are never
searched for further placeholders. K copies or escapes every page.
Lookup compares aligned chunks in K and preserves the first matching
entry. A fixed vocabulary only needs a prefix longer than every word.

* [The streamed comparison](oracle/stream.rs) passes 4,294,967,333
  bytes through 65,537 loans, comparing each page with the original
  release ParamValue::text. Both sides reuse bounded storage. This
  exercises a logical field, without allocating a contiguous 4 GiB AST.
* [Wide public calls](oracle/wide.rs) compare 68 answers byte for byte
  around 64 KiB and at 1 MiB. They include a split inside a four-byte
  scalar, literal placeholder characters, duplicate names, mismatched
  tails, controls, multibyte prefixes and expansion into a 6 MiB line.
* [The limit driver](oracle/limits.rs) exercises 42 logical loan sizes
  per configuration. The K tests also check bad offsets and strides,
  the highest u64 offset and a short escape destination.

## Other checks from the 31 reviews

[The controls](oracle/adapter/controls.py) take their entry list from
the adapter installer. One disposable build contains independently
selectable faults. Each process activates exactly one. The fault calls
K and then returns the original Rust body. Ordinary bytes must still
equal stock Rust. Enabling the result probes must then reject it and
identify a distinct binding. This build runs after the clean integrated
tests and answer comparisons. The installer restores the scratch source
on exit. The control code is absent from the clean adapter.

The checked and wrapping comparisons compile the pinned Rust functions
and the installed bridge with opposite overflow-check and debug-assertion
settings. K selects overflow only for a free function at the largest
index with checks on. The splice comparison catches panics at each of
eight cuts and compares the full state. The bridge applies each K list
whose end was published before a later cut failed. Ordinary K callers
can still discard staged outputs on failure.

The four vendor files and the lead's label match snapshot 007. The
byte check runs before compilation. This group has no floating min/max
tie, platform math, serde decoder or failing stock test to normalize.

## A nonterminating mutant

During the first sweep of this revision, removing the failure decoder's
zero-width guard left the mutated loop on the same invalid input byte.
I stopped that sweep and discarded its counts. The decoder now bounds
the number of attempts by the number of input bytes. The unmodified
standalone suite passed 41 of 41 cases. Removing the same guard failed
step_capacity and step_fragment by result, with 39 of 41 passing.
This exact change is also one of the 51 targeted faults.

The joined verification at 702d3e607a keeps one more runtime check
than the earlier while loop at 2052e0c1ce. At test_steps.lsrk line 74
Lean retains the slice tail check for the byte offset advanced by the
decoded scalar width. The compiler notes identify the site.

## Final verification

The clean archive of 702d3e607a completed in 377 seconds under compiler
3214567e on macOS arm64. All 913 archived file hashes stayed unchanged.
The [run evidence](evidence.json) records 84 freshly refused edits,
zero timeouts and zero survivors. A second scratch verification of the
record identified all 84 as retained, with no fresh refusals claimed.
Seventeen independent changes to the pin, join, shared input, tests,
vectors, sweep code, vendored files and result rows each blocked reuse.

Both drivers agreed on 1,941 answers and all 91 layout checks passed.
All 596 replay tests passed on four engines. All 92 negative tests
passed. The integrated suites passed 167 syntax tests and one dependent
test. The check rejected all 23 generated fallback controls and ran
1,026 probes across 163 routes including three new supporting exports.
The Rust-free group build reproduced the joined source and Wasm bytes.
