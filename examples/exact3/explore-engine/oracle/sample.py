"""Replay committed vectors against a kmutate working copy."""
from pathlib import Path
import results, join, mutate, json, os, subprocess, sys, shutil, tempfile

tests = {
    'prepared': ['audit_spans','audit_cursor','audit_config','audit_utf8','audit_toml','audit_restore','audit_error','decode_', 'exact_fit', 'policy_', 'document','cannot','config_'],
    'data': ['source_','catalogue_'],
    'bfs': ['bfs_0_1','bfs_1_1','bfs_7_1','bfs_5_2','frontier'],
    'host': ['audit_activity','audit_timer','delivery_order','directory','action_', 'reply_', 'slots_', 'bad_text', 'arm'],
    'fixture': ['audit_scalars','measure_bits','measure_runs','mount', 'controls_', 'controller','names'],
    'subject': ['locate_end','audit_key','audit_end','pending','bindings','queue','gate_','loans','dispatch','publication','bad_text'],
    'check': ['audit_wrap','report_', 'expect_', 'retention','controller'],
}
def signature(name):
    # Cover the edited file and selected tests and their vector helpers.
    # Ignore unrelated declarations retained by select for convenience.
    import hashlib, re
    parts = re.split(r'(?m)(?=^(?:(?:pub )?fn |const |sum |(?:pub )?record ))',
                     mutate.select("",join.cases(),tests[name]))
    live=[]
    declarations={}
    for part in parts:
        code=re.sub(r'(?m)^\s*//[^\n]*','',part).strip()
        match=re.match(r'(?:pub )?(?:record|sum|const) (\w+)',code)
        if match:
            declarations[match[1]]=code
        elif code:
            live.append(code)
    for code in live:
        for token in re.findall(r'\b\w+\b',code):
            if token in declarations:
                live.append(declarations.pop(token))
    data=[Path(name+'.lsrk').read_text(), *tests[name], *sorted(live)]
    return hashlib.sha256(json.dumps(data).encode()).hexdigest()

def graph(root):
    """Stage the exact graph, avoiding a copy of unrelated providers per edit."""
    files=Path('oracle/order').read_text().splitlines()
    files+=['fields.lsrk','vendor/plan/values/num_writer.lsrk','vendor/kernel/style/position_try.lsrk']
    files+=['oracle/'+f for f in ('order','join.py','sample.py','mutate.py','results.py',
                                  'private.lsrk','misuse.lsrk','edges.lsrk','vectors.txt','internal.txt')]
    for file in files:
        dest=root/file
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(file,dest)
        assert dest.read_bytes()==Path(file).read_bytes()

def run(root):
    out=Path(os.environ['CARGO_TARGET_DIR'])/'ee_sessions'
    out.mkdir(parents=True,exist_ok=True)
    previous=json.loads(Path('evidence.json').read_text())['kmutate'].get('files',{})
    current={}
    for name in sys.argv[2:] or tests:
        fingerprint=signature(name)
        if len(sys.argv)==2 and previous.get(name,{}).get('sha256')==fingerprint:
            current[name]=previous[name]
            print(name,'retained',current[name]['compiler_pin'],flush=True)
            continue
        print(name,'sweeping',flush=True)
        cmd='python3 oracle/sample.py '+name
        if not (root/'fields.lsrk').exists():
            graph(root)
        invalid=out/(name+'.invalid')
        if invalid.exists(): invalid.unlink()
        result=subprocess.run(['kmutate',root/(name+'.lsrk'),'--root',root, '--run',cmd,
            '--jobs','1','--max','8','--seed','1','--out',out/(name+'.tsv')])
        if invalid.exists(): raise RuntimeError('invalidated native trial for '+name)
        if result.returncode not in (0,1):
            raise RuntimeError(name+' kmutate exit '+str(result.returncode))
        samples=results.classify(out/(name+'.tsv'),Path(name+'.lsrk'))
        current[name]=dict(sha256=fingerprint,compiler_pin=os.environ['K_PIN'],samples=samples)
    (out/'samples.json').write_text(json.dumps(current))

if __name__=='__main__':
    if sys.argv[1]=='run':
        with tempfile.TemporaryDirectory() as tmp:
            run(Path(tmp))
    else:
        path=Path('selected.lsrk')
        assert os.environ['KMUTATE_ROOT']
        def replay(prefixes):
            path.write_text(mutate.select(join.source(),join.cases(),prefixes))
            result=subprocess.run([os.environ['LASER'],'test',path,'--json'],stdout=subprocess.PIPE)
            report=json.loads(result.stdout)
            if not result.returncode:
                assert report['ok'] and [e['status'] for e in report['entries']]==['complete']
            else:
                if any(e['status']=='invalidated' for e in report['entries']):
                    (Path(os.environ['CARGO_TARGET_DIR'])/'ee_sessions'/(sys.argv[1]+'.invalid')).touch()
                sys.exit(result.returncode)
        if sys.argv[1]=='subject':
            # Catch an endpoint overrun before a broader search can fail to terminate.
            replay(['locate_end'])
        replay(tests[sys.argv[1]])

