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

The first stock and adapted runs failed the same six Cargo targets,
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

The pre-edit Update 6 run failed compile_cost on stock alone.
The Notes app used 34,170,943 instructions against a ceiling of
33,762,858. The post-edit run measured 35,323,927 on stock and
34,946,371 with the K adapter. Both exceed the unchanged ceiling.
These counts come from the test's minimum of its samples.
This is a separate compilation workload.

## Test replay boundaries

The lead's PLAN keeps Rust test bodies and assigns compilation to
the driver group. These are missing application calls. No missing K
language feature has been established. The reduced callers under
`repro/` isolate the first missing operation and use scalar stand-ins
for the driver result. They deliberately do not define a fake driver.
The line counts refer to whole test files held below replay status.

### tests/it/vocab.rs, 1,481 lines

The first missing capability is a linked K compiler driver. For
`an_empty_symbol_name_is_no_symbol` even the standalone second source
must go through `cli_compile`. The first also needs bake and runner
state. `laser check repro/vocab.lsrk` reports
`[LSR0102] Error line 4:2 (175..244): unknown K function` `cli_compile`.
See the lead's driver rows for availability. The pipe test also invokes
the separate help and symbols commands. Rust holds the OS descriptors.
The Linux-only /dev/full case is absent from this macOS test binary.

### tests/it/docs.rs, 645 lines

The missing operation is driver compilation with path-aware diagnostics.
`laser check repro/docs.lsrk` reports `[LSR0102] Error line 4:2 (172..260):
unknown K function` `cli_compile_path_all`. The K fixture replay reaches
the full starter sources and the marked blocks. Rust assembles the split
app and exercises warning policy, parser and runner effects. The original
six tests stay enabled.

### tests/it/vocab/entries.rs, 189 lines

The missing operation is the driver's source-to-plan or diagnostic call.
`laser check repro/entries.lsrk` reports `[LSR0102] Error line 4:2
(187..251): unknown K function` `cli_compile`. K can answer the heading
lookup and scan all 71 recipes. The source admission checks for headings,
attributes and keywords still need that driver, as does the notification
diagnostic after the stock assertion in native-views.md.

## Friction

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

### Workspace checks

The aggregate repository gate timed out on the shared host.
`Gate exceeded its 60-second budget.` The separate checks passed for
all seven budget categories, 22 caps tests, issue format, and 2,171
references in 328 LLP documents. No threshold or fixture was changed.
