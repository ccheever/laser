# Catalogue audit response

This is the follow-up to the independent review of 3b5476346. The
review ran Laser 2f0700f0. This lane reran the port on 9d7587d8 with
rustc 1.100.1 and Exact3 fa6a2bcc. See [evidence](evidence.json) for
commands and [the report](REPORT.md) for counts and remaining blocks.

## F1. Admission generation

The earlier cache was a transcription. The gate now reconstructs
all five admission groups, both property maps and the probe index
from K. [admission.lsrk](admission.lsrk) iterates kernel ordinals,
checks the paint and SVG providers, selects target rows, applies
the carried kind rules, assigns unread bits and builds the hash index.
The macro's literal arguments and property kinds are K input data
in [rules.lsrk](rules.lsrk). The Rust adapter consumes the resulting
descriptors for the chosen mask. The runtime keeps an immutable cache
for fast lookup.

The development tool oracle/rules.py resolves enum references to
numbers and checks the committed inputs against admission.in, kernel
schema data and the declarations of the payload types. It runs only
when comparing with Rust or deliberately refreshing inputs. Changing
those source declarations requires refreshing the inputs. The build
and replay do not parse Rust source.

From an archive of the committed files with RUST_TREE unset, run
`./check.sh regenerate` and compare the emitted schema.lsrk under
CARGO_TARGET_DIR/cp_catalogue with the committed file. They matched
byte for byte. The full gate repeats this comparison, checks the
actual Cargo adapter, and compares selection across all 128 masks.
The replay also checks the generated slots against the runtime index
and exact output capacity against one byte and one word short.

## F2. Surviving mutations

* m04 was equivalent. Kinds are 0, 1, 2 and 3. The missing sentinel
  returns early. Both comparisons give 3 for kind 3. The redundant
  clamp was removed. See [mutation-survivors.tsv](mutation-survivors.tsv).
* m16 now meets a native keyboard containing form feed between
  letters. The Rust executable returns three words. The generated
  comparison also includes vertical tab and nonbreaking space, which
  remain part of a word.
* m17 now meets the states x, valued, valued. The stock script
  selects 2. Selecting the last occurrence would produce 4. The
  generated comparison varies the index of the first match.
* oracle/bypass.py seeds m16 and m17 separately in the joined K.
  The fault must compile, then fail an actual Wasm replay assertion.

The first new kmutate pass found a missing field-events case, four
missing JSON error labels and a missing short-buffer case in the new
heading path. The replay now checks flags 127, 1 and 0, every JSON
error label, and exact and insufficient output for [2,3,0]. A second
equivalent change to the reader guard at mask 128 is documented in
the TSV. The guard now compares against 127 and the replay exercises
126 through 129.

## F3. Admission payloads

oracle/matrix.py compiles the original mask-127 SUPPORT and LIST_SUPPORT
expressions with the real Rust enums. It associates each of 152 distinct
expressions with the resulting packed Lower word. Each of the 128 stock
builds must use known expressions. The comparison checks the ordered
key and full word against K for every row. It also checks each active
SUPPORT lookup, full UNREAD triples, guard calls, mutation keys, carried
kinds, reader masks and constants. Together with the schema tables this
covers 183,296 ordered rows in fourteen tables. No table uses a key-only
comparison. Native product integration still uses the default target.

## F4. Refusals

[diagnostics.lsrk](diagnostics.lsrk) supplies public error labels,
including the rejected header codec. The seven schema failure records
come from invoking the unmodified stock build script. They cover
missing arrays, unknown properties, absent valued state, shift overflow,
missing heading, invalid scalar and unknown codec. The 21 JSON error
records come directly from serde_json. The native generated comparison
now checks each error number, label and byte offset. For each
successful row it compares the group, decoded string and
both payloads. Runtime-specific stack frames, source paths and
panic formatting stay with the host.

## F5. Heading emission and state overflow

The first run with the audit vectors failed on every native arm.
The test returned 106 for each of the six ill-typed bounds.

```text
FAIL test_cp_catalogue_schema_5: pilot=Ok(106) arm1=`test_cp_catalogue_schema_5 0 106` arm2=`test_cp_catalogue_schema_5 0 106`
3-arm parity test tests.lsrk: 89/96 passed
```

K now emits a heading literal for [2,3,0], [-1,6], [2], [1.5,6],
[1,4294967296] and "x". The original build script supplies the expected
text. The host writes the initializer and rustc still checks its type.
A missing tuple element produces null as in Rust indexing. The
fallback preserves token spellings, so alternative spellings of the
same JSON number or string can differ from serde_json's canonical
printing in ill-typed declarations. The valid u32 pair uses typed
values. State 32 produces the high bit and state 33 now reports the
specific shift overflow instead of a missing valued state.

## F6. Base copies

All five files were copied from snapshot 006, including radix, pull
and json. oracle/provenance.py checks every vendored K file under
vendor/base against the published snapshots and requires the newest
one. Appending a byte to radix in a disposable copy was refused.
The signed hex escape examples are in the replay.

## F7. Compiler identity and portability

The runner uses K_PIN or LASER_PIN and verifies the commit of a
compiler checkout containing the selected executable. It records
the executable SHA-256 and checks it again at completion. It does
not consult the mutable compiler-pin file. A deliberately incorrect
pin failed the check. For a standalone installed executable the
commit is supplied by the environment and the binary hash identifies
what ran. The CLI has no commit query.

If wasm-ld is absent from PATH the check looks for the version
supplied with rustc. An isolated PATH on Linux exercised this lookup.
The clean archive passed on this Linux host. macOS was not run here.

## F8. Nonliteral equality

The dynamic needles remain in use on the fixed compiler. The
test_cp_catalogue_silent cases exercise equal, different and short
spans. All generated schema names and the lookup and source vectors
also exercise dynamic comparisons on sliced inputs.

## Adapter bypass and integration

The Rust probe compiles the overlay's adapter modules against a
disposable copy of the ABI bindings. First it must reproduce the
stock harvest. Returning the default value early from each of the 32
runtime bindings used there must change the output or fail an
assertion. The native-only reader is covered by the mask matrix and
direct K bypass. Build descriptors are checked by regeneration and
the stock table comparison. The uninstrumented overlay is used for
Cargo. The census remains enabled and its failure still blocks rung 3.

## Rerun results

All 74 faults sampled from 3,634 candidates by kmutate were refused.
This includes the six non-equivalent survivors from the first passes
over the changed K. The two independent audit mutations also failed
their replay as intended.

```text
Audited faults refused {'m16': 'test_cp_catalogue_schema_5 0 1', 'm17': 'test_cp_catalogue_schema_5 0 70'}
```
