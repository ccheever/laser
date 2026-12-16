# Contract syntax steps audit response

Revision 03cc742837 was the integration baseline. The independent
review confirmed all six source files at rung 3 and found no divergent
parser result. This group covers 2,181 physical Rust lines. No assigned
file remains partial or untouched. The coordinator controls rung 4.

## F1. Evidence at the integration revision

The old check compared the graph build against the standalone site's
count. The reviewer saw `AssertionError: graph-native.log` after the
Rust comparisons had passed. The two compiler inputs have different
module boundaries.

The new check verifies both inputs with Lean. For the graph,
oracle/evidence.py compares the entry verification with the entry's
generated ABI, sums the six module reports, and requires both graph
builds to match that sum. For the standalone join it checks the
verification, generated ABI, native build and Wasm build together.
The check also verifies the compiler revision embedded in each ABI.
The same Rust-checked vectors run through both Wasm binaries.

| Update 7 build | Approved | Runtime checks | Total |
| --- | ---: | ---: | ---: |
| Standalone join | 4,399 | 1,743 | 6,142 |
| Graph entry | 4,333 | 1,693 | 6,026 |
| Graph with imports | 4,393 | 1,734 | 6,127 |

The report in the fresh target directory includes hashes for the join,
every graph module and the answer corpora. The lead collector now
reads this directory. The four shared vendor files matched the newest
base snapshot, 007, by content. The stale-base listing describes older
bytes. No vendor edits were needed.

## F2. Repeated work per top-level production

The raw byte entry validated the full source and packed text for every
call. The Rust adapter now uses cs_steps_parse_utf8, lending UTF-8
strings and text assembled from immutable lexer strings. The public
raw byte entry retains validation and delegates to the same parser.
A million UTF-8 comparisons and the malformed-input precedence checks
continue to exercise the checked entry.

The review measured 2,518 ms at 2,500 one-step tests and 105,505 ms
at 20,000. The new scaling check measured 21.15 ms and 136.27 ms.
With a 200,000-byte target at 2,500 tests, it measured 30.61 ms.
Stock Rust measured 17.35, 41.49 and 6.24 ms respectively in the new
run. The two runs had different machine load and compiler revisions.
See [raw samples](oracle/growth.txt) and [method and remaining
costs](research.md#per-production-performance-debt). Reproduce with
`./check.sh bench`. Adapter overhead and repeated JSON number location
work remain performance debts.

## F3. Header case and DEL

The supplemental corpus includes the exact X-Zed and embedded DEL
examples, both ends of ASCII uppercase, adjacent invalid names, tab,
space, tilde, control bytes and non-ASCII values. The public AST and
CST comparisons run before freezing call images. The three-build and
Wasm replays compare those images. Faults 61 and 62 in oracle/seed.py
exclude Z from lowercasing and substitute 126 for 127. Both must fail
on their designated calls.

## F4. MIDI names and Unicode whitespace

The exact nonbreaking and ideographic space example is in
oracle/extra.py. Both input and output ports also exercise whitespace
inside lists, empty fields and adjacent non-whitespace characters such
as U+200B and U+FEFF. The drag reader's leading and interior separators
use the same cases. Fault 63 narrows MIDI trimming to ASCII space and
must fail on the mixed Unicode case.

## F5. Bypasses that give the right answer

The previous hits counted adapter entries before calling K.
oracle/adapter/binding.py now measures completed calls after the actual
ABI return in a disposable binding. The production integration and
benchmark use unmodified generated bindings.

The check extracts all nine entries from the bridge. For each,
oracle/adapter/bypass.py builds a separate negative executable replacing
one entry with the corresponding Rust implementation. The stock answer
must match before the check diagnoses the missing call for that exact
entry. A compiler failure, mismatched answer or unrelated panic cannot
count. All nine substitutions were detected. The check also detects nine
early returns and nine altered K replies. The last control catches an
adapter that calls K but ignores its result.

## F6. Nonliteral equality probes

The audit observed correct answers. test_cs_steps_dynamic_needle now
exercises equality and inequality with borrowed bytes, first and last
byte differences, unequal lengths, and interior and terminal words in
a list. Optimized native, forced ASan/UBSan and Pilot run it. The Wasm
selector matrix checks the launch path against Rust on both builds.

## Additional sweep and limits

Both committed call corpora and the ABI limit checks now run on each
mutated copy. The renewed sweep used all 15 implementation files.
It found a missed stack equality boundary and acceptance of a quoted
failure name. A seven-byte MIDI input now tests six and seven stack
slots and edge slots. Both failure families test quoted and unquoted
identifiers. The reruns rejected those mutants. Fault 64 also pins
the identifier guard in the default check.

Of 48 sampled changes, 45 were refused. The three equivalent survivors
are explained individually in [the ledger](mutation-survivors.tsv).
The cache binds compiler, vendor bytes, K sources, tests and vectors.
Use `./check.sh mutate` for a fresh sweep. The default check verifies
the recorded trials and runs the targeted fault controls each time.

Scratch growth now saturates at the full u32 length, including byte
loans. Tests exercise the arithmetic at the last doubling and the
first impossible size without allocating those buffers. The ABI still
requires representable contiguous token and text slices. The check
does not exercise multi-gigabyte inputs. No f32 min/max, platform
math, serde derives or private Unicode tables occur in the six readers.

## Final run

The default check passed on Linux x86-64 from a git archive of
3afb218ed4 with a warm Cargo target. All 759 syntax files had the
same hashes before and after the check. The lead collector accepted
the fresh [evidence](evidence.json) and both pins. macOS was unavailable.

* Stock Rust matched on 13,142 distinct harvested inputs, 1,115 AST
  and CST cases, 296 private probes and one million generated documents
  including 430,627 refusals. The UTF-8 comparison matched one million
  inputs including 835,416 invalid sequences.
* All 2,585 three-build tests passed. Each Wasm form passed 2,530 calls,
  two runs of the 1,296-pair matrix and the limit checks. The separate
  launch fault and all 61 seeded faults were detected.
* The offline locked integration passed 167 contract-syntax tests and
  one contract-validate test with all six assigned Rust bodies replaced.
