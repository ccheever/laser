from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import asked
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in ('fix/asked.lsrk','shared/fix_asked.lsrk','shared/fix_file.lsrk','fix/oracle/asked.mjs'):
        shutil.copy(path,w)
    (w/'asked.json').write_text(json.dumps(list(asked.data(Path('fix/oracle')))))
    args=[os.environ['LASER'],'build','asked.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('open','get','bind'):
        args+=['--wasm-export','laser_xcli_asked_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','asked.mjs','asked'],cwd=w,check=True)
