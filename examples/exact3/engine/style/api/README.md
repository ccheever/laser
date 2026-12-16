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

Run `./check.sh k` here to verify and build committed K without a Rust
tree. Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR
to absolute paths. Use clang and Node on PATH. Wasm linking and execution
require wasm-ld. Both targets undergo Lean verification even if it is absent.

For `./check.sh` also set RUST_TREE to the Exact3 pin and provide Rust
1.100.1, Cargo with a populated offline cache, Python 3, Git and llvm-ar.
The driver honors CARGO_HOME or uses Cargo's default. It creates private
workspaces under CARGO_TARGET_DIR/exact3-check, resolves the package
subset offline and builds with --offline --locked. It rewrites evidence.json.
Run `./check.sh bench` for paired samples. Shared drivers live under
engine/wire/oracle relative to examples/exact3.

Use style_codec followed by style_parse on its canonical output. Pass
token 4 to style_read_Value, style_read_Origin, style_read_Range,
style_read_SelectionInput, style_read_SelectedDeclaration,
style_read_OmittedReader or style_read_owner as appropriate. Nested
tokens borrow the same workspace, with zero for an absent field.
style_value_new accepts raw property and value bytes and canonical
nested tokens.

style_unpack consumes a root and JSON bytes. It returns the number of
StyleCell rows written in preorder. Count is the number of direct children.
String offsets address a separate buffer of unquoted UTF-8. The caller lends
one row per input byte plus two, input length for decoded strings, and
space for the larger of the input and canonical output in both byte buffers.
Size the tape from that larger capacity. style_pack takes one typed tree,
its row count, the string buffer, two stack words per row and output storage.
It returns the length written. Both functions return zero on failure.
The caller discards partial output and can release all scratch on return.

The adapter projects native Rust fields to and from those rows. It uses
serde_json RawValue for the JSON boundary. K chooses keys and discriminants,
omits absent selection, validates input and writes the JSON. Rust retains the
public Serde interface, Clone and equality traits. The dependent has one unit test
and one compile-fail doc test. An additional host test covers a style
round trip. The original crate has no tests.

The style_codec roots 0 through 7 are Trace, Value, Origin, DefaultOwner,
Range, SelectedDeclaration, SelectionInput and OmittedReader in that
order. Lend a byte workspace as long as input and 4 × (length + 1) u32
words. Success returns the canonical length. Zero means rejected input,
u32::MAX means insufficient storage. Release scratch after the call and
discard all output on error. The format is serde JSON. The adapter
does not offer other Serde data formats or preserve parser diagnostics.

## Scaffolding

The local oracle has 734 lines including vectors, manifests and test
drivers. A further 208 lines under oracle/adapter provide integration
scaffolding. Both counts exclude ported code. Shared drivers are counted
once under wire. See [the audit response](AUDIT-RESPONSE.md) for limits.
