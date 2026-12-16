"""Run only the fixed Rust vectors for the mutated source in a small Wasm module."""
import hashlib,json,os,sys,re,subprocess,tempfile
from pathlib import Path
from replay import replay
from join import join,tool

groups={
    'effects':'at_emit_effect_hooks at_motion_select',
    'motion':'at_motion_select at_motion_wire_name wire',
    'sources':'at_attach_effect_hosts at_attach_navigation_hosts at_attach_development_sources at_select_chrome_badges',
    'app':'at_select_menus at_emit_viewport_hooks at_emit_scroll_base at_emit_app_hooks',
    'routes':'at_route_split_specs at_route_detent_specs at_emit_session_hooks at_emit_owner_hooks',
    'session':'at_emit_session_hooks',
    'owner':'at_emit_owner_hooks',
    'policy':'at_owner_policy',
    'region':'at_owner_policy',
}
def select(k,tests):
    parts={m[1]:m[0] for m in re.finditer(r'^(?:pub )?(?:record|const|fn) (\w+)\b[^\n]*(?:\n+\t[^\n]*)*',k,re.M)}
    def keys(s):
        return set(re.findall(r'\b\w+\b',re.sub(r'b"[^"\n]*"|//[^\n]*','',s)))&parts.keys()
    pending=keys(tests)
    used=set()
    while pending:
        key=pending.pop()
        used.add(key)
        pending.update(keys(parts[key])-used)
    return '\n'.join(v for key,v in parts.items() if key in used)+'\n'+tests

def trial(which,full=False):
    # The baseline unit is assembled once. Substitute the mutated implementation
    # intact. Keep its dependencies, the unit tests and the recorded oracles.
    data=Path(os.environ['WINDOWS_TRIAL']).read_text()
    k=data.replace('// INSERT',Path(which+'.lsrk').read_text())
    Path('trial.lsrk').write_text(k)
    cmd=[os.environ['LASER'],'build','trial.lsrk','--target=wasm32','--lean','--wasm-ld-arg','-zstack-size=1048576','-o','trial.wasm']
    if subprocess.call(cmd,stdout=subprocess.DEVNULL): return 1
    try:
        if subprocess.call(['node',str(tool/'oracle/wasm.js'),'trial.wasm',str(k.count('pub fn test_'))],timeout=8): return 1
        if full: return subprocess.call([os.environ['LASER'],'test','trial.lsrk','--json'])
        return 0
    except subprocess.TimeoutExpired:
        from difflib import unified_diff
        changed=Path(which+'.lsrk')
        with (Path(os.environ['WINDOWS_WORK'])/'nontermination.log').open('a') as out:
            out.writelines(unified_diff((tool/'windows'/changed).read_text().splitlines(True),changed.read_text().splitlines(True),fromfile=which,tofile='mutated',n=0))
        return 1

def prepare(k,rows,name):
    fragment=Path(name+'.lsrk').read_text()
    cases=[r for r in rows if r[0] in groups[name].split()]
    tests=replay(k,cases)
    private={'wire_identity':'motion','wire_start':'motion','no_publication':'effects motion sources app',
             'route_misuse':'routes','route_envelopes':'routes owner session','region_bounds':'region'}
    for test,owners in private.items():
        if name not in owners.split():
            tests=re.sub(r'@export_abi\npub fn test_at_'+test+r'\(.*?(?=@export_abi|\Z)','',tests,flags=re.S)
    reduced=select(k.replace(fragment,''),fragment+'\n'+tests)
    assert fragment in reduced
    return reduced.replace(fragment,'// INSERT')

def identity(k):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    h.update(k.encode())
    for dep in sorted(Path('vendor').rglob('*.lsrk')):
        h.update(str(dep).encode())
        h.update(dep.read_bytes())
    for path in ['oracle/vectors.json','oracle/replay.py','oracle/private.lsrk','oracle/sweep.py','oracle/join.py','../oracle/wasm.js','vendor/style/env.lsrk','order']:
        h.update(Path(path).read_bytes())
    return dict(pin=os.environ['K_PIN'],sha256=h.hexdigest())

def sweep(names):
    k=join()
    rows=[json.loads(r) for r in dict.fromkeys(json.dumps(r) for r in json.loads(Path('oracle/vectors.json').read_text()))]
    work=Path(os.environ['WINDOWS_WORK'])
    results=Path('oracle/mutations')
    results.mkdir(exist_ok=True)
    for name in names:
        path=work/(name+'-trial.txt')
        path.write_text(prepare(k,rows,name))
        command='python3 -B "$WINDOWS_ORACLE/sweep.py" trial '+name
        cmd=['kmutate',name+'.lsrk','--root','.','--max','40','--jobs','2','--fast',command,'--run',command+' full','--out',str(results/(name+'.tsv'))]
        out=results/(name+'.tsv')
        if out.is_file(): out.unlink()
        print(' '.join(cmd),flush=True)
        result=subprocess.run(cmd,env=dict(os.environ,WINDOWS_ORACLE=str(Path('oracle').resolve()),WINDOWS_TRIAL=str(path)))
        print(name,result.returncode,flush=True)
        if not (results/(name+'.tsv')).is_file(): raise RuntimeError(name)

if __name__=='__main__':
    if sys.argv[1]=='trial': sys.exit(trial(sys.argv[2],len(sys.argv)>3))
    sweep(sys.argv[1:] if sys.argv[1]!='all' else groups)
