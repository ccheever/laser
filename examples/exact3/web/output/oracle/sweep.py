"""Run bounded K source mutations with the unmodified committed replay."""
from pathlib import Path
import csv,os,subprocess,sys

def run(work,files):
    dest=work/'sweep'
    dest.mkdir(exist_ok=True)
    env=dict(os.environ,WEB_OUTPUT_PARENT=str(Path('..').resolve()),MUT_TARGET=str(dest))
    command='export CARGO_TARGET_DIR="$MUT_TARGET"; ./check.sh replay'
    if env.get('LANE_ROOT'):
        command='. "$LANE_ROOT/lane-env.sh"; '+command
    for name in files:
        path=dest/(name+'.tsv')
        path.unlink(missing_ok=True)
        cmd=['kmutate',name+'.lsrk','--root','.','--max','3','--run',command,'--out',str(path)]
        p=subprocess.run(cmd,env=env)
        if p.returncode not in (0,1) or not path.exists():
            raise RuntimeError(name+' failed before mutation results')
    return collect(dest,files)

def collect(dest,files):
    import collections
    accepted=set()
    for line in Path('mutation-survivors.tsv').read_text().splitlines()[1:]:
        file,line,_,_=line.split('\t')
        accepted.add((file,line,"<","<="))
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

files=['agent_manifest','config','delivery','document','folded','inventory','local_delivery','measure','paths','publish']
if __name__=='__main__':
    status=run(Path(os.environ['TMPDIR']),sys.argv[1:] or files)
    print(status)
    assert not status['unexplained']
