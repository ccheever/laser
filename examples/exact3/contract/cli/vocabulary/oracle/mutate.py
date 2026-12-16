"""Run a bounded sample against actual committed answers in isolated K copies."""
import hashlib,re,os,sys,shutil,shlex,subprocess,json,gzip,csv
from pathlib import Path
from command_replay import order,tests
from prepare import prepare
from replay import replay

def sample(root):
    import command_replay, views
    sides=['-h','-x','--json','--all','paddin','sortBy','h1','data-foo','aria-foo','slice','tap','contextmenu','press','change','input','resize','every','after','tabs','length','🔔','now','text','navigate','background','symbol','data-','loading','-exact-hit-slop','x-z','symbol','exactMIDI','bad','λ']
    with gzip.open(root/'oracle/commands.jsonl.gz','rt') as file:
        rows=[x for x in map(json.loads,file) if not x[0] or (len(x[0])==1 and x[0][0] in sides) or x[0] in (['--json','symbol'],['--json','slice','paddin'])]
    source=tests(rows)+'\n'+(root/'oracle/bounds.lsrk').read_text()
    source+='\n'+command_replay.section_tests(json.loads((root/'oracle/sections.json').read_text()))
    source+='\n'+views.tests(root,Path(os.environ['RUST_TREE']),command_replay.lit)
    for i,line in enumerate((root/'oracle/frames.tsv').read_text().splitlines()):
        kind,key,value,size=line.split('\t')
        method='command' if kind=='1' else 'note'
        n=len(value.encode())
        assert n==int(size)
        source+=f'''
pub fn test_cli_exact_{i}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{max(1,n)}]=fixed_new()
	if cli_frame_{method}(name: {command_replay.lit(key)}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false
	return dst.as_slice().eq_at(0,{command_replay.lit(value)})
'''
    for path in ['functions','guides']:
        lines=(root/('oracle/'+path+'.tsv')).read_text().splitlines()
        source+='\n'+replay('\n'.join(l for l in lines if l.split('\t')[1] in sides+['tests.md','sensoryFeedback,','/every.md','path','haptics','sort','swipe-to-delete'] or l.startswith(('card\t','concepts\t','functions\t'))),command_replay.lit)
    return source

root=Path(__file__).resolve().parents[1]
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary/mutations'
oracle=root/'oracle'

def digest(paths, pin, extra):
    h=hashlib.sha256(pin.encode())
    for p in sorted(paths):
        h.update(p.name.encode()+b'\0'+hashlib.sha256(p.read_bytes()).digest())
    h.update(extra.encode())
    return h.hexdigest()

def stage(name):
    turn=name=='compile'
    src=work/('turn' if turn else 'input')
    src.mkdir(exist_ok=True,parents=True)
    if turn:
        for f in ['compile.lsrk','compile_call.lsrk','diagnostics.lsrk','shared.lsrk']:
            shutil.copy(work.parent/'turn'/f,src)
        tests=(work.parent/'turn/cases.txt').read_text()
        joined=(src/'compile.lsrk').read_text()
    else:
        for module in order:shutil.copy(root/(module+'.lsrk'),src)
        joined=prepare(root,work)
        tests=sample(root)
    tests+='\n'+extra_tests(name)
    functions=re.findall(r'pub fn (test_\w+)\(',tests)
    assert functions
    trial=tests+'\n@export_abi\npub fn cli_trial() -> u32:\n\tfacets fuel\n'
    trial+=''.join(f'\tif not {fn}(): return {i}\n' for i,fn in enumerate(functions,1))+'\treturn 0\n'
    (work/(name+'.trial')).write_text(joined+'\n'+trial)
    files=list(src.glob('*.lsrk'))+list((root/'vendor').rglob('*.lsrk'))
    files+=[oracle/'mutate.py',oracle/'mutation.js',oracle/'wasm.js']
    if not turn:files+=[oracle/'commands.jsonl.gz']
    pin=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
    return src,digest(files,pin,joined+trial)

def extra_tests(name):
    tests=oracle/'mutation'/f'{name}.lsrk'
    return tests.read_text() if tests.exists() else ''

def trial(name):
    turn=name=='compile'
    src=work/('turn' if turn else 'input')
    target=name+'.lsrk'
    # Use the actual module in kmutate's copy with the identical import join.
    def body(path):
        return '\n'.join(x for x in path.read_text().split('\n') if not x.startswith('from '))
    joined=(work/(name+'.trial')).read_text()
    before=body(src/target)
    assert joined.count(before)==1
    text=joined.replace(before,body(Path(target)),1)
    if not turn:
        for p in (root/'vendor/base').glob('*.lsrk'):shutil.copy(p,p.name)
    Path('trial.lsrk').write_text(text)
    cmd=[os.environ['LASER'],'build','trial.lsrk','--target=wasm32','--wasm-export','laser_cli_trial','-o','trial.wasm']
    if not turn:cmd+=['--wasm-export','laser_cli_vocab_run']
    if subprocess.call(cmd):return 1
    if subprocess.call(['node',oracle/'mutation.js']):return 1
    if not turn:
        return subprocess.call(['node',oracle/'wasm.js','trial.wasm',oracle/'commands.jsonl.gz'],timeout=60)
    return 0

def sweep(name):
    src,key=stage(name)
    trace=work/(name+'.tsv')
    signature=work/(name+'.sha256')
    if signature.exists() and signature.read_text()==key and trace.is_file():
        print(name,'reusing matching trial',key,flush=True)
        return
    signature.unlink(missing_ok=True)
    trace.unlink(missing_ok=True)
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 '+shlex.quote(str(Path(__file__).resolve()))+' trial '+name
    result=subprocess.run(['kmutate',src/(name+'.lsrk'),'--root',src,'--max','40','--jobs',os.environ.get('VOCAB_JOBS','2'),'--out',trace,'--run',cmd],cwd=src)
    rows=list(csv.DictReader(trace.open(),delimiter='\t'))
    assert rows and all(r['result'] in ('refused','SURVIVED') for r in rows)
    assert not result.returncode or any(r['result']=='SURVIVED' for r in rows)
    signature.write_text(key)
    print(name,len(rows),sum(r['result']=='SURVIVED' for r in rows),'survivors',flush=True)

if __name__=='__main__':
    work.mkdir(parents=True,exist_ok=True)
    os.environ['TMPDIR']=str(work)
    if sys.argv[1:2]==['trial']:sys.exit(trial(sys.argv[2]))
    for name in sys.argv[1:] or order+['compile']:sweep(name)
