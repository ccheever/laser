# Format and query replays

The Rust tests retain ownership of their assertions and inputs. Each
case is run at the pinned revision. The test binary that exercises a
collection and the one that uses lists alone require unstripped symbols.

| Rust | K | Lifetime |
|---|---|---|
| support/collection_symbols.rs has_collection_code | plan_has_collection_code | The host runs nm on the executable reported by Cargo. K borrows the complete output and checks UTF-8 before either name. It returns 0 for absent or 1 for selected. Status 2 reports the missing generated codec assertion and 3 reports invalid text. |
| list_maxima.rs | plan_builder_list_with_maximum, Plan admission, list conformance and SHA-256 | One candidate per invocation. Copies at the base and finished snapshots remain distinct. |
| query.rs | query rows and plan validation | The validator borrows the candidate only until the first error or success. |
| format.rs | owned and borrowed decoders, validator, code and value checks | Decoded cells belong to the invocation. No input loan escapes. |

The shared capture in ../oracle/format_inputs.py harvests codec inputs
and builder steps. Coverage here requires an input from every case,
including the ignored link checks. Rust tools and nm remain host calls.

## Reproduction

Run ./format/check.sh. Cargo reports both executable paths. The
unchanged ignored tests run first. The harness sends the same raw nm
output to K and compares it against each named outcome. The 1,048,992
and 1,583,406 byte inputs passed all three builds and Wasm on Linux.
The generator also compared one million inputs with Rust, including
partial names and invalid UTF-8. Six substitutions failed as expected.
The harness has 224 lines and a five-line launcher.
