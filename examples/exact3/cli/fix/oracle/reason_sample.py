from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import reason
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in ('fix/reason.lsrk','shared/fix_reason.lsrk','fix/oracle/reason.mjs'):
        shutil.copy(path,w)
    (w/'reason.json').write_text(json.dumps(list(reason.data(Path('fix/oracle')))))
    args=[os.environ['LASER'],'build','reason.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('store',):
        args+=['--wasm-export','laser_xcli_reason_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','reason.mjs','reason'],cwd=w,check=True)
