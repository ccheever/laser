from pathlib import Path
import re,os,shutil,json

def owner_source(name):
    shared=Path('../shared')
    code='from "types.lsrk" import AppleDrawing, AppleRevision, AppleRowInfo, AppleDrawCommand, AppleFrame\n'
    for file in ['frames','retirements']:
        src=(shared/(file+'.lsrk')).read_text()
        code+=re.sub('^from .*|^pub ','',src,flags=re.M)+'\n'
    return code+Path('owner/'+name+'.lsrk').read_text()

def owners(run,laser,work):
    result={}
    for name in ['worker']:
        (work/(name+'.lsrk')).write_text(owner_source(name))
        info=json.loads(run([laser,'build',name+'.lsrk','--owner','AppleCanvas'+name.title(),'--release','--lean',
            '--emit-abi',name+'abi','--static-lib','libapple_canvas_'+name+'.a','--json']))
        assert info['verification_mode']=='lean4'
        approved=info['lean_ir']['approved']
        result[name]=dict(approved=approved,residual=info['lean_ir']['total']-approved)
        if os.environ.get('APPLE_LIBRARIES'):
            with Path(os.environ['APPLE_LIBRARIES']).open('a') as manifest:
                manifest.write(str(work/('libapple_canvas_'+name+'.a'))+'\n')
    return result
