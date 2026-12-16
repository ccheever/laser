from pathlib import Path as P
import subprocess,os,sys,hashlib,shutil,json,tempfile
def setup(unit):
    deps={'jobs':['scheme','resident','jobs','oracle/jobs'],'scheme':['scheme','oracle/private','oracle/vectors'],
          'resident':['scheme','resident','oracle/walk','oracle/destinations'],
          'publication':['scheme','resident','publication','oracle/products','oracle/markers'],
          'manifest':['scheme','resident','vendor/stamp/types','stamp_projection','vendor/stamp/info','manifest','oracle/values','oracle/manifests']}
    paths=[P(s+'.lsrk') for s in deps[unit]]
    script=P('oracle/mutate.py')
    vendor=list(sorted(P('vendor').rglob('*.lsrk')))
    return paths,vendor,script

def sweep(unit,refresh):
    paths,vendor,script=setup(unit)
    env=os.environ.copy()
    root=P(env['TMPDIR'])
    env['AT_SHARED']=str(P('../types.lsrk').resolve())
    h=hashlib.sha256(env['K_PIN'].encode())
    for p in paths+vendor+[script,P(env['AT_SHARED'])]: h.update(p.read_bytes())
    output=P('oracle/'+unit+'.json')
    if refresh:
        task='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/mutate.py '+unit
        cmd=['kmutate',unit+'.lsrk','--root','.','--max','40','--jobs','2','--run',task,'--out',str(root/(unit+'.tsv'))]
        p=subprocess.run(cmd,env=env,text=True,capture_output=True)
        print(p.stdout[-900:],p.stderr[-800:])
        if p.returncode not in [0,1] or "seeded," not in p.stdout+p.stderr: raise RuntimeError(cmd)
        rows=(root/(unit+'.tsv')).read_text().splitlines()
        assert len(rows)>1
        output.write_text(json.dumps(dict(sha256=h.hexdigest(),rows=rows,command=' '.join(cmd[:-1])+ ' $WORK/'+unit+'.tsv'),indent=2)+'\n')
    result=json.loads(output.read_text())
    assert result['sha256']==h.hexdigest(),unit
    return result
if __name__=='__main__':
    if sys.argv[1]=='sweep':
        for u in sys.argv[2:]: sweep(u,True)
    else:
        paths,vendor,_=setup(sys.argv[1])
        with tempfile.TemporaryDirectory() as folder:
            for p in vendor:
                if p.parent.name=='base': shutil.copy(p,folder)
            shutil.copy(os.environ['AT_SHARED'],folder)
            raw='\n'.join(p.read_text() for p in paths)
            lines=raw.splitlines()
            (P(folder)/'cases.lsrk').write_text('\n'.join(sorted(lines,key=lambda x:not x.startswith('from "')))+'\n')
            if os.environ.get('AT_SDKROOT'): os.environ['SDKROOT']=os.environ['AT_SDKROOT']
            subprocess.run([os.environ['LASER'],'test','cases.lsrk','--pilot-fuel','50000000'],cwd=folder,check=True)
