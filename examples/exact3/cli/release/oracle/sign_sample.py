"""Isolate the signed and unsigned callback tests from unrelated groups."""
import shutil,tempfile,os,subprocess,sys
from pathlib import Path
sys.path.insert(0,'oracle')
import vectors_sign
def definition(name,where):
    text=Path(where).read_text()
    i=text.index('fn '+name+'(')
    return text[i:text.index('\n\n',i)]
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
    w=Path(work)
    shutil.copy('shared/sign_bundle.lsrk',w)
    source=Path('release/sign.lsrk').read_text()
    source+='\n'+definition('xcli_copy','manual/words.lsrk')+'\n'
    source+=definition('ast_step','release/vendor/stamp/stamp.lsrk')+'\n'
    source+=definition('xcli_p_set','parse/line.lsrk')+'\n'
    for name in ('xcli_p_u','xcli_p_b','xcli_p_s','xcli_p_close'):
        source+=definition(name,'parse/output.lsrk')+'\n'
    source+=vectors_sign.replay()
    (w/'sample.lsrk').write_text(source)
    import json
    from sign_extent import extent
    proc=subprocess.run([os.environ['LASER'],'test','sample.lsrk','--json'],cwd=w,capture_output=True,text=True)
    if proc.returncode:
        print(proc.stdout[:850],proc.stderr[:480])
        sys.exit(proc.returncode)
    report=json.loads(proc.stdout)
    assert report['ok'] and [(v['path'],v['status']) for v in report['entries']]==[('sample.lsrk','complete')]
    raw=subprocess.check_output([os.environ['LASER'],'build','sample.lsrk','--release','--lean','--static-lib',
                                 'libsample.a','--emit-abi','abi','--json'],cwd=w)
    assert json.loads(raw)['ok']
    extent(w)
    print('Signing samples',report['passed'],'and 4 native extents',flush=True)
