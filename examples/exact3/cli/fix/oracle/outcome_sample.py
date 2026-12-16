from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import outcome
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in ('fix/outcome.lsrk','shared/fix_asked.lsrk','shared/fix_item.lsrk','shared/fix_outcome.lsrk','shared/fix_file.lsrk','fix/oracle/outcome.mjs'):
        shutil.copy(path,w)
    (w/'outcome.json').write_text(json.dumps(list(outcome.data(Path('fix/oracle')))))
    args=[os.environ['LASER'],'build','outcome.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('open','save','get'):
        args+=['--wasm-export','laser_xcli_outcome_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','outcome.mjs','outcome'],cwd=w,check=True)
