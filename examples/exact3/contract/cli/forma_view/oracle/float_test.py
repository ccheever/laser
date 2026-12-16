"""Only the shadow writer, its oracle vectors and its guard cases."""
from sweep import selected,stage,stage_vendor,P,tempfile,subprocess,os,sys,json
from refusals import packet
def rows():
    return selected('shadow')+P('oracle/floats.jsonl').read_text().splitlines()+[
        json.dumps([23,1,list(packet([0,None,1,'bad',None,None])),'null'])]
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as tmp:
        d=P(tmp)
        stage_vendor(d)
        code=stage('shadow')
        (d/'view.lsrk').write_text(code)
        (d/'rows.jsonl').write_text('\n'.join(rows())+'\n')
        if 'fast' in sys.argv:
            subprocess.run([os.environ['LASER'],'build','view.lsrk','--release','--lean','--target=wasm32','-o','view.wasm'],cwd=d,check=True)
            subprocess.run(['node',P('oracle/wasm.mjs').resolve()],cwd=d,check=True,timeout=10)
        else:
            from inject import inject
            inject()
