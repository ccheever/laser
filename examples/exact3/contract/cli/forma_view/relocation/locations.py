import json,os,shutil,subprocess,sys,tempfile
from pathlib import Path as P
sys.path.insert(0,'oracle')
from stage import stage_vendor
from stage_relocation import join
from refusals import packet
def rows():
    rows=P('relocation/rows.jsonl').read_text().splitlines()
    ok=['f',1,2,'id','param.x',0,0,0]
    for fields in [[],ok[:7],ok[:5]+[1,0,0],ok[:5]+[0,1,0],ok[:5]+[0,0,1],ok+[1],ok[:4]+[None,0,0,0],[None]+ok[1:],ok[:3]+[0]+ok[4:],ok[:5]+[0,0,1,0,0,0,'f',None,'full'],ok[:5]+[0,0,1,0,0,0,'f','name',None]]:
        rows.append(json.dumps([31,0,list(packet(fields)),-2]))
    rows.append(json.dumps([31,0,[],-2]))
    return rows
def wasm(d):
    (d/'rows.jsonl').write_text('\n'.join(rows())+'\n')
    assert int(subprocess.check_output(['node',P('relocation/wasm.mjs').resolve()],cwd=d))==len(rows())
def tests():
    def literal(data):return 'b"'+''.join('\\x%02x'%v for v in data)+'"'
    for i,line in enumerate(rows()):
        op,arg,data,value=json.loads(line)
        n=len(value.encode()) if isinstance(value,str) else value
        yield f"""pub fn test_cli_fv_location_{i}() -> bool:
\tlet s={literal(data)}
\tvar dst: FixedArray[u8,{max(256,n)}]=fixed_new()
\tlet size=cli_fv_relocate(s:,edit dst: dst.as_mut_slice())
"""+(f"""\tif size!={n} or not dst.as_slice().eq_at(0,{literal(value.encode())}): return false
\treturn cli_fv_relocate(s:,edit dst: dst.as_mut_slice().take_mut({n-1}))== -1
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
            assert result['ok'] and result['passed']==len(rows()) and [(e['path'],e['status']) for e in result['entries']]==[('view.lsrk','complete')]
            print('location cases',result['passed'])
