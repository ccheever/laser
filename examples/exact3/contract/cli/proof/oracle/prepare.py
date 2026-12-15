"""Use the exact source inputs from the three CLI tests invoking contract::lean."""
import os
from pathlib import Path
import shutil

here = Path(__file__).parent
cli = Path(os.environ['RUST_TREE']) / 'contract/cli'
source = (cli/'src/lean.rs').read_text()
reference = source[source.index('fn lean_zero('):source.index('fn list<T>')]
Path('reference.rs').write_text('use contract_types::Ty;\nuse contract::lean::string;\n' + reference +
    '\npub fn names(t: &Ty) -> Vec<String> { let mut out=vec![]; record_names(t,&mut out); out }\n'
    'pub fn quoted(t: &str,p: &str) -> Vec<String> { quoted_after(t,p) }\n'
    'pub fn zero(t: &Ty,s: &contract_types::Shapes) -> String { lean_zero(t,s) }\n')
inputs = []
for module, body, binding, name in [
    ('lists','fn a_field_named_length_is_read_and_written_and_lists_still_count()', 'let src = ', 'lengths'),
    ('when', 'const SRC:', 'const SRC: &str = ', 'gate'),
    ('clock_timeline','fn every_entry_point_sees_the_clock()', 'let src = ', 'App'),
]:
    test = (cli/'tests/it'/f'{module}.rs').read_text()
    raw = test.split(body,1)[1] if module!='when' else test
    literal = raw.split(binding,1)[1].split(';\n',1)[0]
    assert literal.startswith(('"','r#"')) and literal.endswith(('"','"#'))
    inputs.append(f'("{name}",{literal})')
Path('inputs.rs').write_text('pub const SOURCES: &[(&str,&str)] = &[\n'+',\n'.join(inputs)+'\n];\n')
for name in ['cases.rs','adapter/types.rs','adapter/strings.rs']:
    shutil.copyfile(here/name,Path(name).name)
shutil.copyfile(here/'adapter/link.rs','link.rs')
# The comparison build alone has one explicit early return per boundary.
adapter = '\n'.join((here/'adapter'/name).read_text() for name in ['strings.rs','terms.rs'])
for name, fallback in [('string','String::new()'),('quoted_after','Vec::new()'),
                       ('ty','String::new()'),('lean_zero','String::new()'),('record_names','()')]:
    needle = 'fn '+name+'('
    assert adapter.count(needle) == 1
    i = adapter.index('{',adapter.index(needle))+1
    adapter = adapter[:i]+'if crate::skip("'+name+'"){return '+fallback+';}'+adapter[i:]
Path('adapted.rs').write_text(adapter)
