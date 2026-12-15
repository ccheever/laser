"""Run a bounded sample against actual committed answers in isolated K copies."""
import os,sys,shutil,shlex,subprocess,json,gzip,csv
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

if __name__=='__main__':
    root=Path(__file__).resolve().parents[1]
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'vocabulary/mutations'
    work.mkdir(exist_ok=True,parents=True)
    os.environ['TMPDIR']=str(work)
    if 'trial' in sys.argv:
        clone=Path.cwd()
        # Only the top-level K modules are changed. Vendor files remain pinned.
        text=(work/'joined').read_text()
        for p in clone.glob('*.lsrk'):
            old=(work/'input'/p.name).read_text()
            new=p.read_text()
            if old!=new:
                def body(s):
                    return '\n'.join(x for x in s.split('\n') if not x.startswith('from '))
                assert body(old) in text
                text=text.replace(body(old),body(new),1)
        for p in (root/'vendor/base').glob('*.lsrk'):shutil.copy(p,clone)
        (clone/'trial.lsrk').write_text(text)
        sys.exit(subprocess.call([os.environ['LASER'],'test','trial.lsrk','--pilot-fuel','500000000']))
    src=work/'input'
    src.mkdir(exist_ok=True)
    for p in order:shutil.copy(root/(p+'.lsrk'),src)
    (work/'joined').write_text(prepare(root,work)+'\n'+sample(root))
    cmd='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 '+shlex.quote(str(Path(__file__).resolve()))+' trial'
    failed=[]
    equivalent=list(csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t'))
    for name in sys.argv[1:] or order:
        print(name,flush=True)
        (work/(name+'.tsv')).unlink(missing_ok=True)
        result=subprocess.run(['kmutate',name+'.lsrk','--root',src,'--max','1','--out',work/(name+'.tsv'),'--run',cmd],cwd=src)
        trace=work/(name+'.tsv')
        if not trace.is_file():failed.append(name);continue
        rows=list(csv.DictReader(trace.open(),delimiter='\t'))
        if not rows or any(r['result']!='refused' and not (r['result']=='SURVIVED' and any(all(r[k]==e[k] for k in ['file','line','was','became']) for e in equivalent)) for r in rows):failed.append(name)
        if result.returncode and not any(r['result']=='SURVIVED' for r in rows):failed.append(name)
    if failed:sys.exit(str(failed))
