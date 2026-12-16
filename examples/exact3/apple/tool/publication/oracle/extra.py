"""Replay product encoding and the typed plist bridge against the Rust bytes."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
from pathlib import Path as P

def preferences():
    rows=P('oracle/manifests.lsrk').read_text().splitlines()
    plist=[row for i,line in enumerate(rows) if line.startswith('pub fn test_plist_') for row in rows[i:i+2]]
    assert len(plist)==46
    return '\n'.join(plist).replace('test_plist_','test_fields_').replace('compare_plist(','compare_preferences(')+'\n'

def sources(unit):
    names=[P(p) for p in P('order').read_text().splitlines() if p not in ('publication.lsrk','jobs.lsrk')]
    if unit=='manifest':
        names.remove(P('record.lsrk'))
        names.extend([P('oracle/values.lsrk'),P('oracle/manifests.lsrk')])
    else:
        names.extend([P('oracle/encoding.lsrk'),P('oracle/records.lsrk')])
    return names

def test(unit):
    with tempfile.TemporaryDirectory() as folder:
        for p in P('vendor/base').glob('*.lsrk'):
            shutil.copy(p,folder)
        body='\n'.join(p.read_text() for p in sources(unit))+'\n'
        if unit!='manifest':body+=preferences()
        joined='\n'.join(sorted(body.splitlines(),key=lambda s:not s.startswith('from ')))
        tests=joined.count('pub fn test_')
        assert tests>0
        joined=joined.replace('pub fn test_','@export_abi\npub fn test_')
        (P(folder)/'cases.lsrk').write_text(joined+'\n')
        if os.getenv('AT_SDKROOT'):os.environ['SDKROOT']=os.environ['AT_SDKROOT']
        subprocess.run([os.environ['LASER'],'build','cases.lsrk','--target=wasm32','--lean',
                        '--release','-o','test.wasm'],cwd=folder,check=True)
        subprocess.run(['node',P('oracle/wasm.js').resolve(),'test.wasm',str(tests)],cwd=folder,check=True)

def sweep(unit,refresh):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    for p in sources(unit)+[P('oracle/extra.py'),P('oracle/wasm.js'),P('oracle/manifests.lsrk')]+sorted(P('vendor/base').glob('*.lsrk')):
        h.update(p.read_bytes())
    output=P('oracle/'+unit+'.json')
    if refresh:
        script='if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/extra.py test '+unit
        target=P(os.environ['TMPDIR'])/(unit+'.tsv')
        args=['kmutate',unit+'.lsrk','--root','.','--max','40','--jobs','1','--run',script,'--out',str(target)]
        result=subprocess.run(args,text=True,capture_output=True)
        print(result.stdout[-600:],result.stderr[-600:],flush=True)
        if result.returncode not in (0,1) or 'seeded,' not in result.stdout+result.stderr:
            raise RuntimeError(args)
        rows=target.read_text().splitlines()
        cmd=' '.join(args[:-1])+' $WORK/'+target.name
        output.write_text(json.dumps(dict(command=cmd,sha256=h.hexdigest(),rows=rows),indent=2)+'\n')
    result=json.loads(output.read_text())
    assert result['sha256']==h.hexdigest(),unit
    return result

if __name__=='__main__':
    if sys.argv[1]=='test':test(sys.argv[2])
    else:
        for name in sys.argv[1:]:
            assert name in ('manifest','record','stamp_projection')
            sweep(name,True)
