# Contract vocabulary

The vocabulary group owns read-only grammar, guide and help data and
one invocation's lookup and rendering state. The command group owns
argv and the stdout and stderr handles, including broken-pipe policy.
The caller lends initialized disjoint buffers and releases them after
consuming a successful prefix. K validates UTF-8 before lookup, chooses
all offsets and order, and refuses short storage with -1, malformed
input with -2 and overflow with -3. Discard unpublished bytes on failure.
No global mutable cache survives a call.

## Interface

These are the target interfaces in the lead's join. See coverage.csv for
implementation status. Record names refer to the lead's schema. Private
views into constant tables hold byte ranges and never retain a loan.

| Rust item | K | Ownership |
|---|---|---|
| functions::Row { call, rule, example } | CliRow | vocabulary grammar |
| functions::Function { name, signature, rows } | CliFunction | vocabulary roster |
| functions::signature | cli_signature | signature writer |
| functions::functions, function | cli_functions, cli_function | ordered roster and row associations |
| vocab::run | cli_vocab_run | flags, seen names, ordered output and exit code |
| card::function_lines | cli_function_lines | standard and intrinsic call views |
| card::TagLine { tags, attrs, events }, tag_lines | CliTagLine, cli_tag_lines | card sections |
| card::steps, operations, part_calls | cli_steps, cli_operations, cli_part_calls | card sections |
| card::How { title, rule, kind, code }, hows | CliHow, cli_hows | fenced examples |
| card::card | cli_card | assembled help |
| concepts::Concept { name, title, names, answer } | CliConcept | guide sections |
| concepts::concepts, concept | cli_concepts, cli_concept | ordered sections and alias lookup |
| concepts::Concept::{contract,text} | cli_concept_contract, cli_concept_text | code and rendered text |
| frames::{note,command} | cli_frame_note, cli_frame_command | static notes and command suffixes |
| recipes::{RECIPES,PATTERNS} | CLI_RECIPES, CLI_PATTERNS | immutable guide tables |
| recipes::{recipe,pattern} | cli_recipe, cli_pattern | basename, aliases, summary and source views |

Rust tests retain their fixture helpers. docs::Block, documents, blocks,
patterns and assemble are test inputs for driver, runner, Forma and parser
checks. The oracle and thin adapter are scaffolding excluded from coverage.

## Checks

Run ./check.sh with the environment in PORTING.md. For ./check.sh bench
use the same ordered frame keys, hits and misses in both optimized
implementations. Compare bytes before timing. Report paired wall times
and memory, with no replacement decision from a shared host.
