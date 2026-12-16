import json,os,shutil,subprocess,sys,tempfile
from pathlib import Path as P
sys.path.insert(0,'oracle')
from stage import stage_vendor
from refusals import packet
def rows():
    rows=P('uses/rows.jsonl').read_text().splitlines()
    for op,arg,fields in [(29,0,[]),(29,0,[None,0]),(29,0,['x',1]),(29,0,['x',0,None]),(30,0,[]),(30,0,[None]*5),(30,0,['a']+[None]*4),(30,1,[]),(30,2,[None]),(30,4,['reason']),(31,0,[]),(31,1,['x'])]:
        rows.append(json.dumps([op,arg,list(packet(fields)),-2]))
    rows.append(json.dumps([29,0,[],-2]))
    return rows
def wasm(d):
    (d/'rows.jsonl').write_text('\n'.join(rows())+'\n')
    assert int(subprocess.check_output(['node',P('uses/wasm.mjs').resolve()],cwd=d))==len(rows())
def tests():
    def literal(data):return 'b"'+''.join('\\x%02x'%v for v in data)+'"'
    for i,line in enumerate(rows()):
        op,arg,data,value=json.loads(line)
        n=len(value.encode()) if isinstance(value,str) else value
        yield f"""pub fn test_cli_fv_query_{i}() -> bool:
\tlet s={literal(data)}
\tvar dst: FixedArray[u8,{max(256,n)}]=fixed_new()
\tlet size=cli_fv_icon_query(op: {op},arg: {arg},s:,edit dst: dst.as_mut_slice())
"""+(f"""\tif size!={n} or not dst.as_slice().eq_at(0,{literal(value.encode())}): return false
\treturn cli_fv_icon_query(op: {op},arg: {arg},s:,edit dst: dst.as_mut_slice().take_mut({n-1}))== -1
""" if n>0 else '\treturn size== -2\n')
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        stage_vendor(d)
        raw=P('server.lsrk').read_text()
        code='\n'.join(l for l in P('writer.lsrk').read_text().splitlines() if not l.startswith(('from "digest','from "codec')))+'\n'+raw[raw.index('fn cli_fv_raw'):raw.index('fn cli_fv_array')]+P('uses/query.lsrk').read_text()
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
            print('icon cases',result['passed'])
