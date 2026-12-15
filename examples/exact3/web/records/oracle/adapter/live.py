"""Rerun the same public-facing calls through the installed K adapter."""
from pathlib import Path
import json

def stage(src):
    (src/'web_records_stage_trace.rs').write_text(Path('oracle/stage_trace.rs').read_text())
    with (src/'build_record.rs').open('a') as f:
        f.write('\n#[cfg(test)] #[path="web_records_stage_trace.rs"] pub(crate) mod web_records_stage_trace;\n')

def add(tree):
    src=tree/'web/src'
    stage(src)
    data=Path('oracle/harvest.rs').read_text()
    # Private receipt layouts are deliberately different. Run every
    # vector before projections through the live carriers unchanged.
    data=data[:data.index('    projections(&mut cases);')]+data[data.index('    std::fs::write(\n        std::env::var'):]
    data=data[:data.index('include!("web_records_fields.rs");')]
    (src/'web_records_live.rs').write_text(data)
    path=src/'provenance.rs'
    orig=path.read_text()
    path.write_text(orig+'\n#[cfg(test)] #[path="web_records_live.rs"] mod web_records_live;\n')
    return orig

def finish(tree,orig,vectors):
    src=tree/'web/src'
    (src/'provenance.rs').write_text(orig)
    (src/'web_records_live.rs').unlink()
    (src/'web_records_stage_trace.rs').unlink()
    (src/'build_record.rs').write_text(Path('oracle/adapter/receipt.rs').read_text())
    expected=json.loads(Path('oracle/vectors.json').read_text())
    end=next(i for i,v in enumerate(expected) if v[0]=='input_error')
    assert json.loads(vectors.read_text())==expected[:end]
    return end

# Test the installed bodies with each body in turn replaced by the Rust
# answer. A correct answer cannot substitute for a successful K call.
required={
    'refusal': {'web_records_refusal':1, 'web_records_leaves':1},
    'compiler_refusal': {'web_records_compiler_file':1, 'web_records_step':2,
                         'web_records_compiler_refusal':1, 'web_records_leaves':1},
    'usage': {'web_usage':1, 'web_records_leaves':1},
}

def diagnostics(tree,rust):
    path=tree/'web/src/diagnostic.rs'
    code=original=path.read_text()
    for name,args in [('refusal','id,message,fix'),('compiler_refusal','error,entry,app'),('usage','message')]:
        start=code.index('{',code.index('fn '+name+'('))+1
        switch=f'''
    #[cfg(test)]
    if std::env::var("WEB_RECORDS_SKIP").as_deref()==Ok("{name}") {{
        return web_records_original::{name}({args});
    }}
'''
        code=code[:start]+switch+code[start:]
    code+='\n#[cfg(test)] #[allow(dead_code)] mod web_records_original {\n'
    code+=(rust/'web/src/diagnostic.rs').read_text()+'\n}\n'
    path.write_text(code+Path('oracle/adapter/diagnostic_tests.rs').read_text())
    return original

def diagnostic_calls(trace):
    from collections import Counter
    calls={name:Counter() for name in required}
    for line in trace.read_text().splitlines():
        case,entry=line.split('\t')
        if '::web_records_live_diag::' in case:
            calls[case.split('::')[-1]][entry]+=1
    return calls

def verify(calls):
    missing=[name for name,expected in required.items()
             if any(calls[name][entry]<count for entry,count in expected.items())]
    if missing:
        raise RuntimeError('Installed diagnostic adapter skipped K',missing)
