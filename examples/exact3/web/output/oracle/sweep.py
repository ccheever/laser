"""Run bounded K source mutations with the unmodified committed replay."""
from pathlib import Path
import csv,os,subprocess,sys

def retained(work):
    """Reuse only unchanged source with every original generated case intact."""
    import re,json,hashlib
    archive=Path('oracle/pre-map')
    data=json.loads((archive/'retained.json').read_text())
    sha=lambda b:hashlib.sha256(b).hexdigest()
    assert sha((archive/'mutations.tsv').read_bytes())==data['tsv']
    text=(work/'replay.lsrk').read_text()
    replay=text[text.index('pub fn test_web_output_0()'):]
    available={sha(t.strip().encode()) for t in re.split('(?m)(?=^pub fn test_web_)',replay) if t.strip()}
    if not set(data['replay']).issubset(available):return {}
    return {name:data['compiler'] for name,digest in data['sources'].items()
            if sha(Path(name+'.lsrk').read_bytes())==digest}

def run(work,files):
    dest=work/'sweep'
    dest.mkdir(exist_ok=True)
    env=dict(os.environ,WEB_OUTPUT_PARENT=str(Path('..').resolve()),MUT_TARGET=str(dest))
    command='export CARGO_TARGET_DIR="$MUT_TARGET"; ./check.sh replay'
    if env.get('LANE_ROOT'):
        command='. "$LANE_ROOT/lane-env.sh"; '+command
    cache=retained(work)
    saved=Path('oracle/pre-map/mutations.tsv').read_text().splitlines()
    for name in files:
        path=dest/(name+'.tsv')
        if name in cache:
            rows=[x for x in saved[1:] if x.startswith(name+'.lsrk\t')]
            path.write_text('\n'.join([saved[0],*rows])+'\n')
            print('Retained',name,cache[name],flush=True)
            continue
        path.unlink(missing_ok=True)
        cmd=['kmutate',name+'.lsrk','--root','.','--max','3','--run',command,'--out',str(path)]
        p=subprocess.run(cmd,env=env)
        if p.returncode not in (0,1) or not path.exists():
            raise RuntimeError(name+' failed before mutation results')
    result=collect(dest,files)
    result['retained']={k:v for k,v in cache.items() if k in files}
    result['swept']=[n for n in files if n not in cache]
    return result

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
                if row['result']!='refused' and (row['file'],row['line'],row['was'],row['became']) not in accepted:
                    unknown.append(row)
            assert sum(counts.values())==3
            result[name]=dict(counts)
            for line in data[1:]:print(line,file=out)
    return dict(counts=result,unexplained=unknown)

files=['agent_manifest','config','delivery','document','folded','inventory','local_delivery','measure','paths','publish','result','errors','workers','delivery_map','publication_files','signed_files','sidecar_files']
if __name__=='__main__':
    status=run(Path(os.environ['TMPDIR']),sys.argv[1:] or files)
    print(status)
    assert not status['unexplained']
