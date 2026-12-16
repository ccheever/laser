from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import item
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in ('fix/item.lsrk','shared/fix_asked.lsrk','shared/fix_item.lsrk','shared/fix_file.lsrk','fix/oracle/item.mjs'):
        shutil.copy(path,w)
    (w/'item.json').write_text(json.dumps(list(item.data(Path('fix/oracle')))))
    args=[os.environ['LASER'],'build','item.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('index','get','append','commit'):
        args+=['--wasm-export','laser_xcli_item_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','item.mjs','item'],cwd=w,check=True)
