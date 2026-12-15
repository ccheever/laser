"""Expose private reference bodies verbatim without changing the checkout."""
from pathlib import Path
import re
def extract(tree, work):
    src=tree/'web/src'
    def read(name): return (src/(name+'.rs')).read_text()
    def function(name, fn):
        s=read(name)
        start=s.index('pub(crate) fn '+fn+'(')
        return s[start:s.index('\n}',start)+2]
    ref=read('reach')
    bodies=[
        'mod events {', function('events','replace_once'), '}',
        'mod control_emission {',function('control/emission','parts'),'}',
        'mod reach {',ref[ref.index('const RUNTIME'):ref.index('pub(crate) fn enabled')],
        ref[ref.index('pub(crate) fn runtime'):],'}']
    for name in ('reach.js',):
        (work/name).write_bytes((src/name).read_bytes())
    inputs=(tree/'web/tests/support/reach.rs').read_text()
    margins=re.findall(r'\("([^"]+)", \d+\.\)',inputs)
    assert margins
    bodies.append('const EDGES: &[&str]=&'+repr(sorted(set(margins))).replace("'",'"')+';')
    path=work/'reference.rs'
    path.write_text('\n'.join(bodies))
    return path
