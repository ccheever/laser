"""Mutation sweep. A file's recorded result is reused only while its source,
every vendored base file and the replay cases it was swept against are
unchanged or extended; the result names the compiler it ran under. Every
other file is swept afresh with kmutate against ./check.sh replay."""
from pathlib import Path
import csv,os,subprocess,sys,re,json,hashlib

ARCHIVES=[Path('oracle/sweep-current'),Path('oracle/pre-map')]
MAX=40
sha=lambda b:hashlib.sha256(b).hexdigest()

def replay_cases(work):
    text=(work/'replay.lsrk').read_text()
    replay=text[text.index('pub fn test_web_output_0()'):]
    tests=[t.strip() for t in re.split('(?m)(?=^pub fn test_web_)',replay) if t.strip()]
    # A local vector now first runs the same script through web_local_delivery_part.
    # Without those lines it is the earlier test, which still runs in full.
    def earlier(t):
        return '\n'.join(l for l in t.splitlines() if 'web_output_replay_parts' not in l and not l.startswith('\tvar small:'))
    return {sha(t.encode()) for t in tests}|{sha(earlier(t).encode()) for t in tests}

def vendored():
    return {p.name:sha(p.read_bytes()) for p in sorted(Path('vendor/base').glob('*.lsrk'))}

def retained(work):
    available=replay_cases(work)
    found={}
    for archive in ARCHIVES:
        if not (archive/'retained.json').exists(): continue
        data=json.loads((archive/'retained.json').read_text())
        assert sha((archive/'mutations.tsv').read_bytes())==data['tsv']
        if not set(data['replay']).issubset(available): continue
        if data.get('vendor',vendored())!=vendored(): continue
        for name,digest in data['sources'].items():
            if name not in found and sha(Path(name+'.lsrk').read_bytes())==digest:
                found[name]=dict(compiler=data['compiler'],archive=str(archive))
    return found

def run(work,files):
    dest=work/'sweep'
    dest.mkdir(exist_ok=True)
    env=dict(os.environ,WEB_OUTPUT_PARENT=str(Path('..').resolve()),MUT_TARGET=str(dest))
    command='export CARGO_TARGET_DIR="$MUT_TARGET/$(basename "$KMUTATE_ROOT")"; ./check.sh replay'
    cache=retained(work)
    for name in files:
        path=dest/(name+'.tsv')
        if name in cache:
            saved=(Path(cache[name]['archive'])/'mutations.tsv').read_text().splitlines()
            rows=[x for x in saved[1:] if x.startswith(name+'.lsrk\t')]
            path.write_text('\n'.join([saved[0],*rows])+'\n')
            print('Retained',name,cache[name],flush=True)
            continue
        path.unlink(missing_ok=True)
        cmd=['kmutate',name+'.lsrk','--root','.','--max',str(MAX),'--jobs','2','--run',command,'--out',str(path)]
        p=subprocess.run(cmd,env=env)
        if p.returncode not in (0,1) or not path.exists():
            raise RuntimeError(name+' failed before mutation results')
    result=collect(dest,files)
    result['retained']={k:v for k,v in cache.items() if k in files}
    result['swept']=[n for n in files if n not in cache]
    return result

def record(work,files,archive=ARCHIVES[0],limit=MAX):
    """Archive fresh sweep results for the files named, under the current compiler."""
    archive.mkdir(exist_ok=True)
    dest=work/'sweep'
    old=json.loads((archive/'retained.json').read_text()) if (archive/'retained.json').exists() else None
    rows=[]
    header=None
    sources={}
    keep=[]
    limits={}
    if old and old['compiler']==os.environ['K_PIN']:
        prior=(archive/'mutations.tsv').read_text().splitlines()
        header=prior[0]
        keep=[n for n in old['sources'] if n not in files]
        rows=[x for x in prior[1:] if x.split('\t')[0][:-5] in keep]
        sources={n:old['sources'][n] for n in keep}
        limits={n:old['max'][n] for n in keep}
    for name in files:
        data=(dest/(name+'.tsv')).read_text().splitlines()
        header=data[0]
        rows+=data[1:]
        sources[name]=sha(Path(name+'.lsrk').read_bytes())
        limits[name]=limit
    (archive/'mutations.tsv').write_text('\n'.join([header,*rows])+'\n')
    replay=replay_cases(work)
    if old and keep: replay&=set(old['replay'])
    (archive/'retained.json').write_text(json.dumps(dict(compiler=os.environ['K_PIN'],max=limits,sources=sources,
        vendor=vendored(),replay=sorted(replay),tsv=sha((archive/'mutations.tsv').read_bytes())),indent=1)+'\n')

def collect(dest,files):
    import collections
    accepted=set()
    for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:]:
        file,line,change,_=line.split('\t')
        was,became=change.split(" to ")
        accepted.add((file,line,was,became))
    result={}
    unknown=[]
    with Path('oracle/mutations.tsv').open('w') as out:
        for name in files:
            path=dest/(name+'.tsv')
            data=path.read_text().splitlines()
            if not result: print(data[0],file=out)
            counts=collections.Counter()
            for row in csv.DictReader(data,delimiter='\t',quoting=csv.QUOTE_NONE):
                source=Path(row['file']).read_text().splitlines()[int(row['line'])-1].strip()
                assert row['source']==source,(row,source)
                counts[row['result']]+=1
                # A mutant that runs past the timeout never lets the check pass.
                if row['result'] not in ('refused','timeout') and (row['file'],row['line'],row['was'],row['became']) not in accepted:
                    unknown.append(row)
            assert sum(counts.values())>=3
            result[name]=dict(counts)
            for line in data[1:]:print(line,file=out)
    return dict(counts=result,unexplained=unknown)

files=['agent_manifest','config','delivery','document','folded','inventory','local_delivery','local_parts','measure','paths','publish','result','errors','workers','delivery_map','publication_files','signed_files','sidecar_files']
if __name__=='__main__':
    work=Path(os.environ['TMPDIR'])
    if sys.argv[1:2]==['record']:
        record(work,sys.argv[2:]); sys.exit()
    status=run(work,sys.argv[1:] or files)
    print(status)
    assert not status['unexplained']
