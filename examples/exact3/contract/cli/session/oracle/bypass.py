"""Negative control on the adapter, independent of Cargo feature selection."""
import re
import os
from pathlib import Path
import subprocess


def probe(root,work,compile_rs,run,report):
    adapter=root/'oracle/adapter'
    cache=(adapter/'cache.rs').read_text()
    view=(adapter/'views.rs').read_text()
    names=sorted(set(re.findall(r'k::(cli_\w+)\(',cache+view+(adapter/'keys.rs').read_text())))
    template=(Path(os.environ['RUST_TREE'])/'contract/cli/src/cache.rs').read_text()
    stats=template[template.index('/// Session-scoped parse/design'):template.index('/// Layer 1 content')]
    (work/'probe_cache.rs').write_text(stats+cache)
    source=(work/'abi/session.rs').read_text()
    for name in names:
        i=source.index('{', source.index('pub fn '+name+'('))+1
        guard='if std::env::args().nth(1).as_deref()==Some("'+name+'"){return Ok(Default::default());}'
        source=source[:i]+guard+source[i:]
    (work/'probe_bindings.rs').write_text(source)
    compile_rs('bypass','-L','.','-lstatic=session')
    run(2,'adapter_control',['./bypass'])
    for name in names:
        trial=subprocess.run(['./bypass',name],cwd=work,capture_output=True,text=True)
        assert trial.returncode==9 and 'adapter check failed:' in trial.stderr,(name,trial)
    report['rungs']['2'].append(dict(name='skip_binding',command='./bypass NAME',refused=len(names),bindings=names))
