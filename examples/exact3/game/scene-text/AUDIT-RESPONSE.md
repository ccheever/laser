# Response to the independent scene-text audit

The audit of 513a16a27 confirmed lex, parse, near, edit and development
as complete. It reported three gaps in the evidence. The incorrect
Unicode result came from a deliberate mutation. The production lexer
already matched Rust and remains unchanged.

## F1. A hex digit after the largest Unicode scalar

[The lexer oracle](oracle/lex.rs) now records seven strings in all three
lexer seed modes. They include the last two scalars, a zero-padded maximum,
the first value above the limit, and `"\u{10ffff0}"`, `"\u{10FFFF1}"` and
`"\u{1100000}"`. The same pieces occur in the million-input generator.
The Rust oracle checks the token tag, decoded bytes, span, position and
diagnostic fields. An extra digit after the maximum produces an empty
string plus an escape diagnostic. The maximum itself decodes successfully.

In a copy with `x<0x10ffff` in st_escape the new replay failed at byte
168842 of the lexer vectors. The full check seeds that exact change and
requires a failed test, including in a clean checkout. It also removes
the reversed-offset check in st_ambiguity (m6). The adapter produces
ordered ends, but direct tests now cover an equal end and an end one
byte past the next boundary. The other seven audit mutations already
had witnesses in the lexer and grammar vectors, generated nearest-name
tests, and wide-count and bake-credit probes.

## F2. An adapter can call K and discard its answer

[The integration driver](oracle/adapter/runtime.py) now tests two
different failures per observed binding. The original ST_SKIP control
fails before the call. ST_WRONG waits for the ABI status to indicate
success and changes the returned value or output buffer while preserving
`Ok`. Each trial runs one originally passing Rust case in a fresh process.
It must report the substitution marker and a failed test. The trace,
the required binding list and the two control results must agree.
The receipt maps each binding to its witnesses under
`rungs.3.bypass_refused` and `rungs.3.answers_changed`.

For st_lex the substitute is K's valid token stream for empty input. The
required witness is the unmodified acceptance test case_6_durations.
With the actual adapter it failed after receiving the empty stream. In
a disposable overlay I reproduced the reviewer's fault by calling K,
discarding the result and executing Rust's original lexer. The blocked
call still failed, but the successful substitution printed the marker
and passed that case. The new gate rejects that outcome independently of benchmark timing.

Other controls include an empty parse tape, a missing search result,
a refused path, a missing tool, an empty diagnostic array and an empty
baked part. A few text consumers need an invalid UTF-8 byte to make
decoding fail. Such a failure demonstrates that the adapter consumes
the output. Exact spelling is tested separately by the Rust comparisons.
Neither the controls nor the inventory claim every assertion depends on
every output byte. A replayed row still means every case reached K.

## F3. Wasm size differed by host

The previous Linux and macOS builds ran the same 903 paths with different
binary sizes. The byte count remains a measurement of the local build.
[The Node runner](oracle/wasm.mjs) now encodes each actual return length
and successful output together with the original input and hashes the
resulting records. The check compares that SHA-256 and the record count
with the committed path vectors. The receipt records the host, artifact
hash and answer hash separately under `rungs.1.wasm_artifact`. This run
was on macOS arm64. I did not run the new compiler on Linux x86-64.

As a control, I appended a custom section named `review` to a disposable
Wasm copy. The file grew from 271,573 to 271,582 bytes and its binary
hash changed. Both runs returned the same 903 records with SHA-256
`5405e11a92bd9340af52e8789457a3daf7a0ebb0980d702d0d832d002e432775`.
Flipping one expected output byte or changing one expected refusal
length in separate vector copies made the Node check fail in both cases.

## Additional work on the partial resident module

[Resident K](resident.lsrk) now validates field boundaries, writes
diagnostic arrays and encodes baked reply fields, including the two
fixed-width hexadecimal digests. Rust supplies the diagnostic fields,
the rendered Diagnostic, encoded part and values. The comparison uses
the original Rust diagnostics function and the formatting tail of baked.
Both run on a million generated inputs, plus 24 new committed records.
The replay checks malformed UTF-8, short buffers at every prefix of a
sample reply, trailing bytes, and missing, descending and excess field
offsets. In the resident suite, `each_answer_is_the_one_shot_answer`
failed separately when K's array was replaced by `[]` and when its
baked fields were replaced with an empty part. The row stays partial. Rust still owns the cache, dispatch to
the mixed checker, edit replies, bake selection and host streams.

## Additional mutation sample

I used seed 5 for a fresh sample across all 16 local K files. The
[driver](oracle/mutate.py) reads the file in kmutate's working copy.
Use the filename stem as the last argument. For example,

```sh
kmutate grammar.lsrk --root . --run 'python3 -B oracle/mutate.py grammar' --seed 5 --timeout 50
```

I first used the sample during development to identify weak boundaries.
I then sampled the 15 unchanged modules from a fixed copy and the updated
resident module with its new formatters. Every unchanged copy passed.
Of 624 changes, 601 produced ordinary nonzero exits, including possible
build refusals. Two more timed out inside the native runner. Replaying
the exact edits separately confirmed both timeouts, in the bake memo walk
at line 38 and the end-of-input loop in grammar at line 272. I kept
these two timeouts separate from the 601 ordinary exits.

I then put an eight-iteration limit on just those loops in scratch
copies of the same joined source. For a graph with one edge from node
zero to leaf one and no emitting parts, replacing `memo[child]==0`
with `true` pushes the finished leaf again with no edge progress. For
a single end token at depth zero, replacing `depth==0` with `false`
leaves both the token and depth unchanged. The original loops completed
both inputs under the limit. Both changed loops hit the limit. All three
Laser test arms agreed. This separate bounded experiment explains the
timeouts. The original code and the sample driver have no such counter.

I applied the 21 surviving changes at their original byte offsets to
the strengthened tests. Nine produced mismatches, three led to runtime
errors, and nine preserve results. See [the table](mutation-survivors.tsv)
for lex 140, lib 3 and 4, near 120, resident 81, scene 113, bake 103,
development 14 and parse 19. The table retains earlier samples as well.
The added tests cover numeric formatting, frame lengths, storage,
misordered graph and edit ranges, indentation text, dedent recovery,
terminal parser states and successful bake responses. This is a sample,
not an exhaustive proof of all guards.

## Final verification

The clean archive of aaa3cd144 ran the whole check on
macOS-27.0.1-arm64-arm-64bit with compiler 91ed8193 and rustc 1.100.1 (20ddd0171 2026-11-25).
All 72 tests passed on each replay arm with 9,991 saved records
and every one of 64 directed mutations failed. The generated comparison
ran 13 million inputs, including the extra resident checks on the transport
family. The integrated scene-text suite passed 211 active tests, both
release measurements passed, and Lantern Isle passed 11 tests as a
build dependent. All 77 bindings had a witness for both negative controls.
See [the receipt](evidence.json) and [the inventory](coverage.csv).

Rung 3 has 40 rows, rungs 1 and 2 have none, and rung 0 has two.
Five source files are complete. The other source rows are ten partial
and one untouched. Of the test files, 18 are replayed, seven partial
and one untouched. The native process entry and the independent Cargo
dependency check remain untouched. Allocations above four GiB and the debug-only
unchecked nesting stress case remain unverified.
