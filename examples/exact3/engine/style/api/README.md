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
