import json,os,shutil,subprocess,sys,tempfile
from pathlib import Path as P
sys.path.insert(0,'oracle')
from stage import stage_vendor
from refusals import packet
def join(d,code):
    shutil.copyfile('assets/rows.lsrk',d/'asset_rows.lsrk')
    head,body=P('assets/plan.lsrk').read_text().split('\n',1)
    return head+'\n'+code+'\n'+body
def cases():
    rows=[json.loads(s) for s in P('assets/rows.jsonl').read_text().splitlines()]
    for fields in [[],[0,0,0],[0,1,0,0],[0,0,1,0,None,0],[0,0,1,0,'a',None],[0,0,0,1,None,3,0],[0,0,0,0,0],[0,0xffffffff,0,0],[0,0,0xffffffff,0],[0,0,0,0xffffffff]]:
        rows.append([list(packet(fields)),-2])
    a=[4,98,0]
    b=a+[4,99,0]
    name="long-name"
    requests=[[j,dict(file=name+'/assets/',package=name),[]] for j in (0,1)]
    rows.append([list(packet([0,0,2,1,name,len(a),*a,name,len(b),*b,None,len(b),*b])),json.dumps(requests,separators=(',',':'))])
    for sizes in [[0,0xffffffff,1,0],[0,1,0xffffffff,0],[0,0,1,0xffffffff]]:
        rows.append([list(packet(sizes)),-2])
    return rows+[[[],-2]]
def wasm(d):
    (d/'asset.jsonl').write_text(''.join(json.dumps(x)+'\n' for x in cases()))
    assert int(subprocess.check_output(['node',P('assets/wasm.mjs').resolve()],cwd=d))==len(cases())
def literal(data):return 'b"'+''.join('\\x%02x'%v for v in data)+'"'
def tests():
    for i,(data,value) in enumerate(cases()):
        n=len(value.encode()) if isinstance(value,str) else value
        yield f"""pub fn test_cli_fv_assets_{i}() -> bool:
\tlet s={literal(data)}
\tvar dst: FixedArray[u8,{max(256,n)}]=fixed_new()
\tlet size=cli_fv_asset_plan(s:,edit dst: dst.as_mut_slice())
"""+(f"""\tif size!={n} or not dst.as_slice().eq_at(0,{literal(value.encode())}): return false
\treturn cli_fv_asset_plan(s:,edit dst: dst.as_mut_slice().take_mut({n-1}))== -1
""" if n>0 else '\treturn size== -2\n')
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        stage_vendor(d)
        code=join(d,'\n'.join(l for l in P('writer.lsrk').read_text().splitlines() if not l.startswith(('from "digest','from "codec'))))
        if 'fast' in sys.argv:
            (d/'view.lsrk').write_text(code)
            subprocess.run([os.environ['LASER'],'build','view.lsrk','--release','--lean','--target=wasm32','-o','view.wasm'],cwd=d,check=True)
            wasm(d)
        else:
            (d/'view.lsrk').write_text(code+'\n'+'\n'.join(tests()))
            r=subprocess.run([os.environ['LASER'],'test','view.lsrk','--json'],cwd=d,text=True,stdout=subprocess.PIPE)
            if r.returncode:print(r.stdout[:700]);sys.exit(1)
            result=json.loads(r.stdout)
            assert result['ok'] and result['passed']==len(cases()) and [(e['path'],e['status']) for e in result['entries']]==[('view.lsrk','complete')]
            print('asset cases',result['passed'])
