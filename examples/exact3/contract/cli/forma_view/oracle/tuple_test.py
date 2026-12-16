import json,os,subprocess,shutil,sys,tempfile
from pathlib import Path as P
from stage import stage_vendor
from refusals import packet

def join(d,source):
    for name in ['tuple_rows','tuple_index']:shutil.copyfile(name+'.lsrk',d/(name+'.lsrk'))
    return P('tuples.lsrk').read_text().split('// Borrow')[0]+source+'\n// Borrow'+P('tuples.lsrk').read_text().split('// Borrow')[1]

def literal(data):
    return 'b"'+''.join('\\x%02x'%n for n in data)+'"'

def invalid():
    trace=['a',1,1,'a',1,1,0,1,1,0,'b']
    for i in range(len(trace)):yield [list(packet(trace[:i])),list(packet([])),-2]
    for fields in [trace+[0], [None,0,0],['a',1,1,None,0,0],trace[:-1]+[0],trace[:-2]+[1,'b'],trace[:4]+[0xffffffff,0],trace[:7]+[0xffffffff,1],trace[:7]+[1,0xffffffff]]:
        yield [list(packet(fields)),list(packet([])),-2]
    yield [list(packet(trace)),list(packet(['bad'])),-2]
    yield [[],list(packet([])),-2]
    yield [list(packet(trace)),[],-2]
def tests(vectors):
    for i,(s,axes,expected) in enumerate(vectors):
        n=len(expected.encode()) if isinstance(expected,str) else expected
        yield f"""pub fn test_cli_fv_tuples_{i}() -> bool:
\tlet s={literal(s)}
\tlet axes={literal(axes)}
\tvar dst: FixedArray[u8,{max(n,128)}]=fixed_new()
\tlet result=cli_fv_tuples(s:,axes:,edit dst: dst.as_mut_slice())
"""+ (f"""\tif result!={n} or not dst.as_slice().eq_at(0,{literal(expected.encode())}): return false
\treturn cli_fv_tuples(s:,axes:,edit dst: dst.as_mut_slice().take_mut({n-1}))== -1
""" if n>=0 else '\treturn result== -2\n')
def stage(d):
    stage_vendor(d)
    return join(d,'\n'.join(P(name+'.lsrk').read_text() for name in ['imports','writer','answers','base','packages','reach']))
def wasm(d,vectors):
    (d/'tuples.jsonl').write_text(''.join(json.dumps(row)+'\n' for row in vectors))
    assert int(subprocess.check_output(['node',P('oracle/tuple_wasm.mjs').resolve()],cwd=d))==len(vectors)
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        code=stage(d)
        vectors=list(invalid())
        p=P('oracle/tuples.jsonl')
        if p.exists():vectors+=[json.loads(line) for line in p.read_text().splitlines()]
        if 'fast' in sys.argv:
            (d/'view.lsrk').write_text(code)
            subprocess.run([os.environ['LASER'],'build','view.lsrk','--release','--lean','--target=wasm32','-o','view.wasm'],cwd=d,check=True)
            wasm(d,vectors)
            sys.exit()
        (d/'tuple_test.lsrk').write_text(code+'\n'+'\n'.join(tests(vectors)))
        r=subprocess.run([os.environ['LASER'],'test','tuple_test.lsrk','--json'],cwd=d,stdout=subprocess.PIPE,text=True)
        if r.returncode:print(r.stdout[:1200]);sys.exit(1)
        data=json.loads(r.stdout)
        assert data['ok'] and data['passed']==len(vectors) and [(e['path'],e['status']) for e in data['entries']]==[('tuple_test.lsrk','complete')]
        print('tuple cases',data['passed'])
