# Development style facts

| Rust interface | K counterpart | Owner |
|---|---|---|
| StyleRange | style range schema | K stores file and six unsigned coordinates |
| StyleOrigin | style origin schema | K tagged records for authored, shared, token, omitted, component_default, inherited and default, with nested binding or default and ordered links |
| DefaultOwner | style owner tag | K checks platform or css |
| StyleValue | style value schema | K owns node, property, value, origin and optional selection |
| SelectedDeclaration | style selection schema | K owns candidates, optional winner and inputs |
| SelectionInput | style input schema | K selects condition, state or mode fields and reads |
| StyleTrace | style trace array | K preserves order and duplicates |
| OmittedReader | style omitted schema | K checks all seven fields and refuses unknown keys |
| Serialize, Deserialize, Clone, PartialEq, Eq | style_codec and canonical byte ranges | K validates JSON, resolves tags, normalizes strings and writes fields in declaration order. Canonical values can be copied and compared by bytes |

The caller lends UTF-8 input, workspace and output capacity for one synchronous call.
K controls allocation inside those bounds. Only a successful result publishes bytes.
The oracle directory is test scaffolding.

Run `./check.sh` here to regenerate evidence. Run `./check.sh bench` for
the single round-trip workload. These source lane-env.sh and use the
shared wire/oracle drivers and lane Cargo cache. The local oracle has
208 lines and the separate Rust adapter generator has 75. Its generated
glue retains native types, transports JSON with RawValue, calls K and
projects the validated fields into those types. The dependent has one
ordinary test and a compile-fail doc test. A separate host test exercises
an actual style answer. No tests originate in exact-style-api itself.

The style_codec roots 0 through 7 are Trace, Value, Origin, DefaultOwner,
Range, SelectedDeclaration, SelectionInput and OmittedReader in that
order. Lend a byte workspace as long as input and 4 × (length + 1) u32
words. Success returns the canonical length. Zero means rejected input,
u32::MAX means insufficient storage. Release scratch after the call and
discard all output on error. The format is serde JSON. The adapter
does not offer other Serde data formats or preserve parser diagnostics.
