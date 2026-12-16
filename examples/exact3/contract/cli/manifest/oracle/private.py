"""Stage the exact two crate-private methods with their original external types."""
def methods(rust,work):
    src=(rust/'contract/cli/src/manifest.rs').read_text()
    block=src[src.index('    pub(crate) fn linked_locals'):src.index('    /// Resolve the replacement executor')]
    (work/'private.rs').write_text('''use contract::EventStream;
use serde_json::{Value,json};
pub struct Manifest{pub json:Value}
impl Manifest {
'''+block+'''
}
pub fn streams(m:Manifest) -> Result<Value,String>{
    let file=contract_syntax::parse("component App:\\n  state n = 0\\n  resource feed = loadFeed() as shape Current\\n  action tick:\\n    n = n + 1\\n  view:\\n    text \\"Hello\\"\\n").unwrap();
    let root=m.json.get("root").map(|_|&file.components[0]);
    if let Some(c)=root {
        assert_eq!(json!(c.resources.iter().map(|r|&r.name).collect::<Vec<_>>()),m.json["root"]["resources"]);
        assert_eq!(json!(c.actions.iter().map(|r|&r.name).collect::<Vec<_>>()),m.json["root"]["actions"]);
    }
    Ok(Value::Array(m.event_streams(root)?.into_iter().map(|(name,x)|json!([name,x.on_event,x.on_open,x.on_end,x.idle_ms])).collect()))
}
''')
    auth=(rust/'contract/cli/src/manifest/auth.rs').read_text()
    with (work/'private.rs').open('a') as f:
        f.write((__import__('pathlib').Path(__file__).parent/'context.rs').read_text())
        f.write('\nimpl Manifest {\n')
        f.write(auth[auth.index('    pub(crate) fn web_account_of('):auth.index('    /// Read and validate PKCE')])
        f.write('}\n')
        f.write(auth[auth.index('pub(crate) fn valid_secret'):auth.index('fn auth_whitespace')])
        f.write(auth[auth.index('fn auth_required(name:'):])
