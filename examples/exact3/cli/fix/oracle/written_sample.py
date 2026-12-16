from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import written
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in ('fix/written.lsrk','shared/fix_reason.lsrk','shared/fix_written.lsrk','fix/oracle/written.mjs'):
        shutil.copy(path,w)
    (w/'written.json').write_text(json.dumps(list(written.data(Path('fix/oracle')))))
    args=[os.environ['LASER'],'build','written.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('store','size'):
        args+=['--wasm-export','laser_xcli_written_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','written.mjs','written'],cwd=w,check=True)
