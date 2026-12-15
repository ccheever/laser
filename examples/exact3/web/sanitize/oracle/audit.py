"""Refuse deliberate faults and account for every kmutate survivor."""
from collections import Counter
import csv
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
from mutate import closure, work

# An expected failure must make a real result differ on the same vectors.
FAULTS = [
    ('script', 'u003c', 'u003C'),
    ('style', '2f style','2f STYLE'),
    ('image','imageSource needs','imageSource wants'),
    ('media','media src needs','media src wants'),
    ('href','href needs','href wants'),
    ('route','Unsafe href','unsafe href'),
    ('fragment','routeHrefBase(r.slice(0,i))','routeHrefBase(r.slice(0,0))'),
    ('hook count','if again>=0: return -10','if again<0: return -10'),
    ('hook message','restore the DOM','repair the DOM'),
    ('equal length impostor','base_compare(a: token, b: name)==0','token.len==name.len'),
    ('SVG core','circle,ellipse','circle,oval'),
    ('local definitions','stop,clipPath','stop,clippath'),
    ('SVG root','depth!=0','depth>1'),
    ('namespace','x3a-','x3b-'),
    ('paint','s: b"url(#"','s: b"url(#x"'),
    ('local ID','id.len>64','id.len>=64'),
    ('attributes','style,filter,mask','style,FILL,mask'),
    ('SVG URL','word: b"url("','word: b"uul("'),
    ('CSS limit','value.len>256','value.len>=256'),
    ('MathML tags','mfrac,msqrt','mfrac,msqRt'),
    ('MathML attributes','display,mathvariant','DISPLAY,mathvariant'),
    ('capacity','s.len>dst.len-n','s.len>=dst.len-n'),
    ('URL choice','sink: 1, custom:', 'sink: 2, custom:'),
    ('style lookahead','rest.len<7: break','rest.len<6: break'),
    ('script dashes','if c!=45: dashes=0','if c!=46: dashes=0'),
    ('hook kept for the next part','(WEB_SANITIZE_ROUTE.len-1)','(WEB_SANITIZE_ROUTE.len-2)'),
    ('carried hook','if count==1: return -10','if count==2: return -10'),
    ('kept reference','if kept<WEB_SANITIZE_KEPT: state','if kept<WEB_SANITIZE_KEPT-1: state'),
    ('compacted ring','for k in 0..<10:','for k in 0..<9:'),
    ('head length','total<=as_u64(4294967295)','total<as_u64(4294967295)'),
    ('part minimum','s.len<WEB_SANITIZE_PART','s.len<=WEB_SANITIZE_PART'),
    ('cut scalar','valid>as_u64(s.len): return -2','valid>as_u64(s.len)+1: return -2'),
]


def targeted(stage,run):
    original = Path('sanitize.lsrk').read_text()
    path = work/'seed.lsrk'
    wasm = work/'seed.wasm'
    refused = stage['seeded_refused'] = []
    for label, good, bad in FAULTS:
        assert original.count(good)==1, good
        path.write_text(closure(original.replace(good,bad)))
        run(os.environ['LASER'],'build',path,'--release','--lean','--target=wasm32','-o',wasm)
        run('node','oracle/wasm.mjs',wasm,work/'rows.bin',reject=True)
        refused.append(label)


def audit(stage,clean,maximum):
    src = work/'source'
    src.mkdir(exist_ok=True)
    shutil.copyfile('sanitize.lsrk',src/'sanitize.lsrk')
    out = work/'faults.tsv'
    env = dict(os.environ,WEB_MUTATE=str(Path('oracle/mutate.py').resolve()))
    command = 'python3 -B "$WEB_MUTATE"'
    cmd = ['kmutate',str(src/'sanitize.lsrk'),'--root',str(src),'--max',str(maximum),
           '--jobs','2','--seed','1191','--timeout','90','--out',str(out),'--run',command]
    stage['commands'].append(clean('WEB_MUTATE=$GROUP/oracle/mutate.py '+shlex.join(cmd)))
    p = subprocess.run(cmd,env=env,text=True,capture_output=True)
    log = p.stdout+p.stderr
    (work/'faults.log').write_text(log)
    print(log[-1000:],flush=True)
    if p.returncode not in (0,1):
        raise RuntimeError(log[-2000:])
    inspect(stage,out,log,maximum)


def inspect(stage,out,log,maximum):
    match = re.search(r'(\d+) possible faults, trying (\d+); unchanged copy passed',log)
    assert match
    with out.open() as stream:
        rows = list(csv.DictReader(stream,delimiter='\t'))
    assert len(rows)==int(match[2])==min(int(match[1]),maximum)
    counts = Counter(r['result'] for r in rows)
    stage['kmutate']=dict(counts,possible=int(match[1]))
    assert not counts.keys()-{'refused','SURVIVED'}
    def keys(entries):
        return Counter(tuple(e[k] for k in ('file','line','class','was','became')) for e in entries)
    found = keys(r for r in rows if r['result']=='SURVIVED')
    with Path('mutation-survivors.tsv').open() as stream:
        notes = list(csv.DictReader(stream,delimiter='\t'))
    assert all(r['reason'].strip() for r in notes)
    reviewed = keys(notes)
    assert not found-reviewed,found-reviewed
    if maximum>=int(match[1]):
        assert found==reviewed,reviewed-found
        shutil.copyfile(out,'oracle/faults.tsv')
        stage['results']='oracle/faults.tsv'
        stage['reviewed']='mutation-survivors.tsv'
        stage['log']=log.splitlines()[:2]
