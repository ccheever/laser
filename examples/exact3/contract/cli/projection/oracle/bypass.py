"""Withhold each native answer separately in a disposable oracle build."""
from pathlib import Path
import os,re,shutil,subprocess

def verify(work,run,bindings,harness):
    root=work/'skip'
    root.mkdir(exist_ok=True)
    for f in [*work.glob('*.rs'),*work.glob('*.contract'),work/'libprojection.a']:
        shutil.copy(f,root)
    if not (root/'deps').exists():(root/'deps').symlink_to(work/'deps',target_is_directory=True)
    api=(root/'projection.rs').read_text()
    names=[]
    def fault(m):
        name=m[1]
        names.append(name)
        return m[0]+f'''
    if std::env::var("SKIP_ENTRY").as_deref()==Ok("{name}") {{
        eprintln!("bypassed {name}");
        return Ok(Default::default());
    }}'''
    api=re.sub(r'(?m)^pub fn (cli_\w+)\(.*\) -> Result<.*?\{',fault,api)
    (root/'projection.rs').write_text(api)
    writer=root/'tests_json.rs'
    adapter=writer.read_text()
    for kind,params in [('tests_json','tests'),('authored_json','tests, properties')]:
        at=adapter.index('\n',adapter.index('pub fn '+kind+'('))
        adapter=adapter[:at]+f"""
    if std::env::var("RUST_WRITER").as_deref()==Ok("{kind}") {{
        eprintln!("substituted {kind}");
        return reference::{kind}({params});
    }}"""+adapter[at:]
    writer.write_text(adapter)
    run(2,'skip_bindings',*bindings,cwd=root)
    run(2,'skip_link',*harness,cwd=root)
    run(2,'skip_control','./harvest',cwd=root)
    refused=[]
    for name in names:
        args=['./harvest']
        if name=='cli_projection_quote':args.append('generated')
        r=subprocess.run(args,cwd=root,capture_output=True,text=True,env=dict(os.environ,SKIP_ENTRY=name))
        (root/(name+'.log')).write_text(r.stderr)
        if not (r.returncode and 'bypassed '+name in r.stderr and 'panicked at' in r.stderr):
            raise RuntimeError((name,r.returncode,r.stderr[-300:]))
        refused.append(name)
    assert names
    substitutions=[]
    for kind in ('tests_json','authored_json'):
        for mode in ([],['generated']):
            args=['./harvest',*mode]
            r=subprocess.run(args,cwd=root,capture_output=True,text=True,env=dict(os.environ,RUST_WRITER=kind))
            (root/('-'.join([kind,*mode])+'.log')).write_text(r.stderr)
            assert r.returncode and 'substituted '+kind in r.stderr and 'missing K publication for '+kind in r.stderr, r.stderr[-500:]
            substitutions.append('RUST_WRITER='+kind+' '+' '.join(args))
    return dict(command='SKIP_ENTRY=<name> ./harvest [generated for quote]',refused=refused,
                rust_fallbacks_rejected=substitutions)
