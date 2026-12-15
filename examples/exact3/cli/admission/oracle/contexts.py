"""Compare the whole check_admit consumer on plans compiled from CLI tests."""
import json,os,re,shutil
from pathlib import Path
import install_check

def fixtures(run,w):
    tests=run.tree/'cli/tests'
    authored=(tests/'table/authored.rs').read_text()
    table=(tests/'table.rs').read_text()
    for case,src,marker in [('bindings',authored,'check_pairs_unsupported_bindings'),
                            ('svg',authored,'conditional_root_drawing'),
                            ('commands',table,'native_command_refusals'),
                            ('locale',table,'locale_admission_points'),
                            ('modules',table,'module_refusals_locate')]:
        t=src.split('fn '+marker,1)[1].split('\n#[test]',1)[0]
        def write(name,data):
            path=w/'fixtures'/case/name
            path.parent.mkdir(parents=True,exist_ok=True)
            path.write_text(data)
        write('app.contract',t.split(' = r#"',1)[1].split('"#;',1)[0])
        if case in ['commands','modules']:
            write('copy.contract',t.split('let child = r#"',1)[1].split('"#;',1)[0])
        if case=='locale':
            write('ui/caption.contract',json.loads(t.split('let child = ',1)[1].split(';',1)[0]))
        for name,data in re.findall(r'"([^"]+\.json)",\s*br#"(.*?)"#',t,re.S):
            write(name,data)

def compare(run,oracle,w,capture=False):
    fixtures(run,w)
    src=run.tree/'cli/src/ops'
    for name in ['check','check_overlays','check_admit']:
        shutil.copy(src/(name+'.rs'),w)
    shutil.copy(oracle/'context_cases.rs',w)
    path=w/'check_admit.rs'
    with path.open('a') as f:f.write('\n'+(oracle/'probe_context.rs').read_text())
    run.link(w/'context_cases.rs','stockcontext')
    original=run.run(w/'stockcontext')
    print('Stock context',len(original.splitlines()),flush=True)
    install_check.install(oracle,w/'check.rs',with_sites=True)
    run.link(w/'context_cases.rs','kcontext','--cfg','typed','-L','.','-lstatic=manual')
    actual=run.run(w/'kcontext')
    if original!=actual:
        for i,(a,b) in enumerate(zip(original.splitlines(),actual.splitlines())):
            if a!=b:raise AssertionError((i,a[:440],b[:440]))
        raise AssertionError('lengths differ')
    if capture:(oracle/'context.jsonl').write_text(original)
    assert original.encode()==(oracle/'context.jsonl').read_bytes()
    run.report['context_cases']=len(original.splitlines())
    print('K context',run.report['context_cases'],flush=True)
    from trace_context import trace
    trace(run,oracle,w,original,capture)
