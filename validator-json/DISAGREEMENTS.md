# Differential discrepancies and adjudication

[observed] The original 36,157-case suite has no discrepancies. The added 395
profile cases produce three distinct arm-(b) acceptance discrepancies, all
within one depth-accounting defect class. Every mutually accepted result has
identical canonical bytes and numeric kinds. The raw findings remain in
[agreement-edges.json](agreement-edges.json); no expectation is changed to make
that command pass.

[observed] Exact cases, with indices in the combined 36,552-case suite:

| Index | Source bytes, using repetition notation | Open containers at the peak | JsonSpec / Rust / Laser O3 / Laser O0 | simdjson arm (b) |
|---|---|---:|---|---|
| 36545 | `"[" * 1025 + "]" * 1025` | 1025 | refuse | accept |
| 36547 | `'{"a":' * 1024 + '{}' + '}' * 1024` | 1025 | refuse | accept |
| 36548 | `'[' * 1024 + '{}' + ']' * 1024` | 1025 | refuse | accept |

[inferred] **Resolution: the specification is correct; arm (b)'s contract
adapter is wrong.** [CONTRACT.md](../showcase/json/CONTRACT.md), paragraph
beginning “The shared call boundary”, limits the number of *simultaneously
open arrays/objects* to 1,024. An empty array or object is still an open
container between its opening and closing bytes. The distinction between
empty and nonempty containers cannot waive that bound. RFC 8259 §§4–5 admit
both kinds of container, and §9 permits a parser to impose a depth limit.
This is a mismatch with the named local limit, not a claim that upstream
simdjson violates the unrestricted RFC grammar. The decision follows those
clauses independently of which arms agree.

[observed] The pinned simdjson 5.0.4 source explains the mismatch:
`src/generic/stage2/json_iterator.h` handles empty array/object visits at
lines 147–148, 176–177 and 217–218 before its nonempty-container `depth++`
and maximum-depth checks at 159–160 and 207–208. The local
[simdjson_bridge.cpp](../showcase/json/harness/simdjson_bridge.cpp) allocates
1,025 internal slots to admit 1,024 nonempty containers. The combination also
admits an empty container inside those 1,024. A scalar inside 1,025 nonempty
containers is correctly refused; an empty container at that position is
accepted. Additional directed calls at depths 1,023–1,026 confirmed this
pattern for arrays, objects, and an empty object within arrays.

[inferred] The incumbent adapter needs an exact container-depth check, included
inside tier-(i)/(iii) timing. Merely reducing simdjson's allocation to 1,024
slots would incorrectly refuse some valid depth-1,024 documents. A correction
must retain those acceptances and refuse all three cases above. Changes to
that timed path require fresh incumbent measurements; this lane supplies
the classification and regression cases with its specification and dump tools.
Tier (ii) has no depth claim and should keep its existing lexical boundary.

[observed] The supplementary runner deliberately returns **exit 1** and lists
both an acceptance mismatch and a directed-expectation failure for each input:
six records, three inputs, one defect class. It does not whitelist the defect
or silently project the rejected spec result over the incumbent result.
`JsonSpec.emptyDepth1025` additionally proves the empty-array refusal in Lean.

[observed] To reproduce from `validator-json/`, after building the two binaries:

```sh
python3 - <<'PY'
from pathlib import Path
Path('raw').mkdir(exist_ok=True)
Path('raw/depth-repro.json').write_bytes(b'[' * 1025 + b']' * 1025)
PY
../showcase/json/harness/target/release/json-harness --check raw/depth-repro.json --arm b-simdjson --tier 3
../showcase/json/harness/target/release/json-harness --check raw/depth-repro.json --arm a-rust --tier 3
LAKE_JOBS=1 LEAN_NUM_THREADS=1 python3 ~/projects/laser-lanes/_orch/lean-guard.py raw/depth-repro.log .lake/build/bin/json-spec --one raw/depth-repro.json raw/depth-repro.bin
```

[observed] The first check reports `valid: true`, the second `valid: false`,
and the guarded Lean log reports `accepted=false`. The complete reproduction
is `python3 differential.py --extra-edges --raw raw/with-edges --output
agreement-edges.json`, which preserves all original cases and all new edges.
