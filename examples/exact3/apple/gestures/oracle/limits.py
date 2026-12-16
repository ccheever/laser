"""Force allocation failures without replacing any owner method."""
import hashlib,json,os,runpy,shutil,subprocess,sys,tempfile
from pathlib import Path
from test import joined

def budget_test():
    root=Path(os.environ.get('GESTURE_OUT',os.environ['TMPDIR']))
    with tempfile.TemporaryDirectory(dir=root) as here:
        d=Path(here)
        shutil.copyfile(root/'types.lsrk',d/'types.lsrk')
        src=d/'limited.lsrk'
        code=joined(d)
        for field,n in [('cues: Arena[u64]',8),('rows: Arena[AppleGesturePacked]',1),
                        ('frame_text: Arena[u8]',2),('data: Arena[u8]',1)]:
            original=field+'=arena_new(0)'
            assert code.count(original)==1
            code=code.replace(original,field+f'=arena_new({n})')
        src.write_text(code+'\n'+Path('oracle/limits.lsrk').read_text())
        output=d/'limits.wasm'
        cmd=[os.environ['LASER'],'build',str(src),'--release','--lean','--target=wasm32','-o',str(output),'--json']
        build=json.loads(subprocess.check_output(cmd,text=True))
        result=json.loads(subprocess.check_output(['node','oracle/wasm.mjs',output],text=True))
        assert result['passed']==3
        return dict(result,sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
                    approved=build['lean_approved'],residual=build['lean_total']-build['lean_approved'],
                    commands=['$LASER build limited.lsrk --release --lean --target=wasm32 -o limits.wasm --json',
                              'node oracle/wasm.mjs limits.wasm'])

if __name__=='__main__':
    if sys.argv[1:]==['--fault']:
        base=os.environ['GESTURE_OUT']
        runpy.run_path('oracle/fault.py')
        os.environ['GESTURE_OUT']=base
    print(json.dumps(budget_test()))
