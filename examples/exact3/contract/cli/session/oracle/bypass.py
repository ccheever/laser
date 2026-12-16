"""Negative control on the adapter, independent of Cargo feature selection."""
import hashlib
import re
import os
from pathlib import Path
import subprocess
import sys
from collections import Counter


def required_bindings(root, adapter, work):
    digests=dict(line.split() for line in (root/'oracle/bindings.sha256').read_text().splitlines())
    # Inspect the actual four generated sources. Inferring required names
    # solely from the new code would let deleting a call shrink the test.
    sys.path.insert(0,str(adapter))
    try:
        import build
        calls=Counter()
        for name in build.owners:
            source=(build.source/'contract/cli/src'/name).read_text()
            rendered=build.adapt(name,source)
            assert hashlib.sha256(rendered.encode()).hexdigest()==digests[name],name
            if name=='session.rs':
                methods=[]
                for method in ['retained','retained_mut']:
                    i=rendered.index('pub fn '+method+'(')
                    methods.append(rendered[i:rendered.index('\n    }',i)+6])
                (work/'probe_kept.rs').write_text('impl Cell {\n'+'\n'.join(methods)+'\n}\n')
                start=rendered.index('pub fn source_graph(')
                end=rendered.index('\n    }',start)+6
                method=rendered[start:end]
                # Fault C leaves both call sites in the rendered text. Exercise it
                # after the digest check so only runtime evidence can refuse it.
                early=method.replace('fn source_graph(', 'fn early_graph(', 1)
                at=early.index('{')+1
                early=early[:at]+"""
        return match self.source_graph_base(path) {
            Ok(base) => base.tail(),
            Err(graph) => graph,
        };
""" +early[at:]
                (work/'probe_graph.rs').write_text('impl GraphSession {\n'+method+
                    '\n#[allow(unreachable_code)]\n'+early+'\n}\n')
            calls.update((name,k) for k in re.findall(r'k::(cli_\w+)\(',rendered))
    finally:
        sys.path.pop(0)
    expected={}
    for line in (root/'oracle/bindings.txt').read_text().splitlines():
        file,key,n=line.split()
        expected[file,key]=int(n)
    assert calls==expected,(Counter(expected)-calls,calls-Counter(expected))
    return sorted({key for file,key in expected})


def probe(root,work,compile_rs,run,report):
    adapter=root/'oracle/adapter'
    cache=(adapter/'cache.rs').read_text()
    names=required_bindings(root,adapter,work)
    import build
    rendered=build.adapt('retained.rs',(build.source/'contract/cli/src/retained.rs').read_text())
    kept=rendered.split('use crate::cx::CompileCx;',1)[1].split('pub struct Retained',1)[0].rsplit('///',1)[0]
    retention=rendered[rendered.index('use session_bindings::ffi as k;'):rendered.index('/// Build the app')]
    (work/'probe_retention.rs').write_text(kept+retention)
    template=(Path(os.environ['RUST_TREE'])/'contract/cli/src/cache.rs').read_text()
    stats=template[template.index('/// Session-scoped parse/design'):template.index('/// Layer 1 content')]
    (work/'probe_cache.rs').write_text(stats+cache)
    source=(work/'abi/session.rs').read_text()
    for name in names:
        i=source.index('{', source.index('pub fn '+name+'('))+1
        if name in ('cli_compile_session_source_graph','cli_graph_finish'):
            mark=1 if name=='cli_compile_session_source_graph' else 2
            j=source.index('LaserError::from_status(st)?;',i)+len('LaserError::from_status(st)?;')
            source=source[:j]+f'crate::GRAPH_CALLS.fetch_or({mark},std::sync::atomic::Ordering::SeqCst);'+source[j:]
        guard='if std::env::args().nth(1).as_deref()==Some("'+name+'"){return Ok(Default::default());}'
        source=source[:i]+guard+source[i:]
    (work/'probe_bindings.rs').write_text(source)
    compile_rs('bypass','-L','.','-lstatic=session')
    run(2,'adapter_control',['./bypass'])
    for path in ('ok','no'):
        trial=subprocess.run(['./bypass','early_graph',path],cwd=work,capture_output=True,text=True)
        assert trial.returncode==9 and 'missing graph binding' in trial.stderr,trial
    report['rungs']['2'].append(dict(name='reject_graph_return',command='./bypass early_graph PATH',refused=2))
    for name in names:
        trial=subprocess.run(['./bypass',name],cwd=work,capture_output=True,text=True)
        assert trial.returncode==9 and 'adapter check failed:' in trial.stderr,(name,trial)
    report['rungs']['2'].append(dict(name='skip_binding',command='./bypass NAME',refused=len(names),bindings=names))
