from pathlib import Path
import os,sys
def build(w):
    cwd=Path.cwd()
    try:
        os.environ["AT_WORK"]=str(w)
        os.chdir(cwd.parent)
        sys.path.insert(0,str(cwd.parent/'oracle'))
        import combined
        return combined.build([r['group'] for r in combined.manifest() if list(combined.sources(r['group']))])
    finally:
        sys.path.pop(0)
        os.chdir(cwd)
if __name__=='__main__':
    import json
    w=Path(os.environ["TMPDIR"])
    result=build(w)
    (w/'combined.json').write_text(json.dumps(result,indent=2))

def run_vectors(w):
    import json,shutil,subprocess
    d=w/'joined'
    shutil.copy('oracle/wire.rs',d)
    cases=[]
    for r in map(json.loads,open(Path(os.environ.get('PREBUILT_LEAD','..'))/'selection/oracle/vectors.jsonl')):
        if 'wire' not in r: continue
        frame=b''
        if 'sources' in r:
            h=r['wire_header'].encode()
            frame=len(h).to_bytes(4,'little')+h+r['wire_swift'].encode()
        cases.append([r['wire'],r['scratch'],max(11,r['capacity']),max(1,r.get('span_bytes',0)),frame.hex(),0,int(bool(r.get('sources'))),int(r.get('wire_router',False))])
    count=3*len(cases)
    for line in Path('oracle/rows.tsv').read_text().splitlines():
        op,arg,raw,result=line.split('\t')
        if op=='links':
            cases.append([raw,0,11,0,result,1,arg,1])
            count+=1
    (d/'wire.tsv').write_text(''.join('\t'.join(map(str,r))+'\n' for r in cases))
    subprocess.run(['rustc','--edition=2021','-Awarnings','wire.rs','-L.','-lstatic=at','-o','wire'],cwd=d,check=True)
    assert int(subprocess.check_output(['./wire'],cwd=d))==count and count>2
    return count
