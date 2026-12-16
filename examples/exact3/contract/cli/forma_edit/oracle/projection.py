"""Run the pinned add/remove bodies against explicitly supplied declaration spans.

Some guard inputs are intentionally outside the source parser's grammar.
Replace only the parser call, keeping both edit bodies verbatim.
"""
from stage import rust,here

def module():
    s=(rust/'contract/cli/src/forma_param_lines.rs').read_text()
    body=s[s.index('fn split('):]
    parse='let file = contract_syntax::parse(text).map_err(|e| e.message)?;'
    assert body.count(parse)==2
    body=body.replace(parse,'let file = supplied;').replace('fn add(text:', 'fn add(supplied:&File,text:').replace('fn remove(text:', 'fn remove(supplied:&File,text:')
    return 'mod projected {\nuse super::ParamLine;\n'+(here/'projection.rs').read_text()+body+'\n}\n'

def sweep(work):
    s=(rust/'contract/cli/src/forma_param_lines.rs').read_text()
    line=s[s.index('pub(crate) struct ParamLine'):s.index('/// A word:')]
    (work/'edit_sweep.rs').write_text(line+module()+(here/'edit_sweep.rs').read_text())
    return ['rustc','--edition=2024','-Awarnings','-O','edit_sweep.rs','-L','native=.','-l','static=forma_edit']
