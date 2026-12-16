# Contract CLI vocabulary

## Integration

At Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f the original Rust
suite is red. A focused run of the unmodified integration binary reports
`FAILED. 55 passed; 6 failed; 0 ignored; 0 measured; 1867 filtered out`.
Both binaries execute the same 307 vocabulary invocations. The six
assertions in the vocabulary tests concern the following.

| Test | Stock output or cause |
|---|---|
| a_hyphenated_name_no_built_in_has_says_so_before_the_module_note | `outline-width: style attribute` |
| contextual_attributes_are_refused_elsewhere | `every CONTEXTUAL entry needs a case`, including `-exact-lift-background` and `-exact-lift-shape` |
| entries::diagnostics_and_recipes_name_no_retired_exact_mjs_tooling | `native-views.md` still references `ExactModule` |
| every_concepts_code_compiles_and_its_names_are_its_own | `toast:15: [lower-material-placement]` on backgroundMaterial on text |
| no_name_prints_the_card_and_all_prints_every_table | The negative min hint about the ± key is missing |
| the_grammars_words_each_answer_in_under_a_kilobyte | `send` answers in 1241 bytes |

The stock and adapted runs failed the same six Cargo targets,
compile_cost, it, llp1248_wave1, pages, ported and vnext. The original
it process aborts at stack_depth::deep_whens_fit_a_small_stack with
`fatal runtime error: stack overflow, aborting`. Keep that failure.
Bisect the rest of the list to recover the cases the abort skipped.
The test fixture and compiler fixes belong to the reference owners.
The six docs.rs tests drive the compiler and runner. Other tests also
call symbols, compile and the host. The Linux-only /dev/full case is
absent on macOS. The lane has no authority to replace those producers
or edit the Rust tests. No whole test file is claimed as replayed.

### Instruction ceiling

The Update 7 pair measured 34,623,369 instructions on stock and
34,473,315 with the K adapter for the Notes app. Both exceed the
unchanged 33,762,858 ceiling. In one earlier Update 6 run only stock
exceeded the ceiling.
These counts come from the test's minimum of its samples.
This is a separate compilation workload.

## Test replay boundaries

The shared call and diagnostic records are available. The remaining
gaps are application producers. The reduced examples in repro/ now
exercise the actual shared protocol. Run ./check.sh differential to
stage the unchanged imports and check each pending request with
optimized native, ASan/UBSan and Pilot. Each example stops before
manufacturing a plan or an error. See NOTES.md for the producer list.

### tests/it/vocab.rs, 1,481 lines

The image source in an_empty_symbol_name_is_no_symbol first requests a
parse at stage 12 (repro/vocab.lsrk). Text validation through stage 19
still needs the producer's File and Plan. Content and concept examples
use the path producers too. Bake and runner state, help and symbols
and OS pipe handling remain outside this group. The Linux-only /dev/full
test does not run on this Mac.

### tests/it/docs.rs, 645 lines

The starter read at stage 10 must supply source to stage 11. The
lowerer must return a plan and optional map or joined diagnostics,
plus unsorted warnings with ranks and the syntax refusal flag.
repro/docs.lsrk checks that progress. K orders and suppresses warnings.
K also matches the three-route assembly from the split guide. Rust
still parses tests and checks Forma examples and runner effects.

### tests/it/vocab/entries.rs, 189 lines

repro/entries.lsrk shows the clock pass at stage 13 after the parser
lends a file. The shared record holds an ID. The producer must supply
the actual file state, plan and diagnostic payloads for headings,
attributes, keywords and notification command refusals.

## Friction

### Selective imports

Importing only cli_compile_begin and cli_compile_resume in the small
examples produced "[LSR0203] missing type `CliCompileCall` required by
import from `compile_call`". Importing CliCompileCall in the same list
worked. I wanted an inferred local result type to suffice for field
reads when its declaring module is already known.

### Borrowed fixture rows

A shared public row allowed a K arena in the replay to own guide fields.
Passing `rows.as_slice()` for an arena of records gave
`[LSR0107] unknown Arena method` `as_slice`. Passing the borrowed
`Arena[CliVDocBlock]` to the sibling worked. I wanted the same slice
projection as for an arena of bytes.

### Imported no-allocation proof

Rust's lookup in vocab.rs relies on contract-lower's spelling data.
The unchanged lower port certifies cl_style_names_lookup and
cl_style_names_renamed_token. An import through cl_text to the base UTF-8
validator failed with the following gate output.

```
Lean certify gate failed on `tryout` (724 residual site(s)): cl_style_names_lookup failed certify no_alloc, cl_style_names_renamed_token failed certify no_alloc
```

Reduced before compiler update 6 with two sibling files. In leaf.lsrk use

```
pub fn cli_v_leaf(s: Slice[u8]) -> u32:
    facets no_gc, fuel
    return s.len
```

In reader.lsrk use

```
from "leaf.lsrk" import cli_v_leaf
@export_abi
pub fn cli_v_reader(s: Slice[u8]) -> u32:
    facets no_gc, fuel
    certify no_alloc
    return cli_v_leaf(s)
```

Running `laser build reader.lsrk --release --lean --static-lib libreader.a`
reported the following.

```
Lean certify gate failed on `reader` (0 residual site(s)): cli_v_reader failed certify no_alloc
```

Explicit certification on the leaf succeeds. I joined base/text
unchanged at staging time to keep the proof local. I wanted the
diagnostic to identify the missing certificate on the imported edge.
No Rust validation fallback is used.

### Counted scans

In recipes.rs the first sentence of joined comment lines uses split_once.
A K `for i in a..<b` containing a nested `for j in 0..<dots` and a
continue failed. The first large listing loop in vocab.rs also
failed after translation. The original outputs were

```
Lean certify gate failed on `tryout` (94 residual site(s)): cli_v_summary (function 19) failed Lean cutpoint check, cli_pattern (function 20) failed Lean cutpoint check
Lean certify gate failed on `tryout` (629 residual site(s)): cli_v_listing (function 85) failed Lean cutpoint check, cli_vocab_list (function 86) failed Lean cutpoint check
```

A reduced counted scan alone passed. I could not isolate either
failure to a smaller stand-alone operation. The working K scans forward
with `while cut<b` for sentence boundaries and emits each listing section
in a separate helper. I wanted the certificate failure to point to the
specific loop and its failed condition. There is no remaining compiler
blocker for these operations.

### Route assembly

The first version kept route scanning and body indentation in one K
test. The checker reported
`Lean certify gate failed on docs_tests (128 residual site(s)): test_cli_v_navigation (function 178) failed Lean cutpoint check`.
Extracting the body writer let the same three-route assertion pass.
A location for the failed loop would have shortened the reduction.

The initial binding probe also tried to mark stderr after a retry
had given it a zero-byte buffer. The probe now reserves at least one
byte for each stream on a marked retry. The production binding still
uses the exact requested lengths.

### Workspace checks

The aggregate repository gate timed out on the shared host at 60.15
and 60.12 seconds. The cap tests, issue checker and ref-check each
reported ETIMEDOUT in the aggregate run.
`Gate exceeded its 60-second budget.` The separate checks passed for
all seven budget categories, 22 caps tests, issue format, and 2,305
references in 337 LLP documents. No threshold or fixture was changed.
