"""Perturb successful returns separately from the root skipped-call gate."""
import os
import re
import subprocess
from pathlib import Path


changes = {
    'ks_storage_render': "if out_ret>0 && !dst.is_empty() { dst[0]=b'X'; }",
    'ks_storage_stderr': 'if out_ret.op==3 { out_ret.key=33; }',
    'ks_storage_file': "if state.op==1 && state.key==0 && out_ret>0 { path[0]=b'X'; }",
    'ks_style_props_pixels': "if out_ret>0 { dst[0]=b'?'; }",
    'ks_style_props_set_resolved': 'if out_ret==2 { out_ret=0; }',
    'ks_storage_resolve': 'if out_ret==2 { out_ret=0; }',
    'ks_storage_capture': 'for r in pool { if r.payload==64 { r.bits=0; } }',
    'ks_storage_project': 'data[9+2*64]=0;',
    'ks_storage_inherit': 'saved[2].bits=0;',
    'ks_storage_set_fields': 'if out_ret==2 { out_ret=0; }',
    'ks_storage_typed': 'out_ret^=1;',
    'ks_storage_relative': 'if out_ret.count>0 {dst[0].valueBits^=1;}',
}


def instrument(path):
    text=path.read_text()
    exports={'ks_style_props_pixels','ks_style_props_set_resolved'}
    for module in ('snapshot', 'relative', 'resolved', 'file', 'diagnostic', 'typed'):
        code=Path('storage',module+'.lsrk').read_text()
        exports.update(re.findall(r'@export_abi\npub fn (\w+)\(',code))
    assert exports==changes.keys(),exports
    for name,change in changes.items():
        start=text.index('pub fn '+name+'(')
        end=text.index('\n}',start)
        at=text.index('    Ok(out_ret)',start,end)
        # Run K, check its status, then change a well-formed answer. A
        # forwarding method that computes its own answer will survive.
        text=text[:at]+f'''
    static CHANGE:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *CHANGE.get_or_init(||std::env::var("KS_CHANGE").as_deref()==Ok("{name}")) {{
        {change}
    }}
''' +text[at:]
    path.write_text(text)


def audit(target,expected):
    exe=target/'integrated/release/examples/storage'
    baseline=subprocess.check_output([exe],timeout=45)
    assert baseline==expected
    refused=[]
    for name in changes:
        env=dict(os.environ,KS_CHANGE=name)
        if name in ('ks_storage_render','ks_storage_stderr'):
            # Observe a successful write with different bytes, including
            # one sample of each of the three internal formats.
            for i in [1,9,17,25]:
                def stream(e):
                    return subprocess.run([exe,'messages',str(i)],env=e,capture_output=True,check=True,timeout=45).stderr
                normal=stream(os.environ)
                assert normal.endswith(b'\n') and stream(env)!=normal,(name,i)
        elif name in ('ks_storage_set_fields','ks_style_props_set_resolved'):
            resolver=[exe,'resolve']
            assert subprocess.check_output(resolver,env=env,timeout=45)!=subprocess.check_output(resolver,timeout=45)
        elif name=='ks_storage_file':
            work=target/'ks-build'
            out=work/'changed-build'
            out.mkdir(exist_ok=True)
            def build(e):
                return subprocess.check_output([work/'skip/entry'],cwd=work/'integrated/kernel/style',
                                               env=dict(e,OUT_DIR=str(out)),timeout=45)
            assert build(os.environ)!=build(env),name
        else:
            answers=subprocess.check_output([exe],env=env,timeout=45)
            assert answers!=baseline, 'unused successful K output: '+name
        refused.append(name)
    return refused
