from pathlib import Path
import tempfile,os,shutil,json,sys,subprocess
sys.path.insert(0,'oracle')
import projection

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    for path in [*Path('vendor/base').glob('*.lsrk'),Path('shared/fix_rows.lsrk'),Path('fix/oracle/projection.mjs')]:
        shutil.copy(path,w)
    parts=['from "pull.lsrk" import base_pull','from "json.lsrk" import base_unquote',
           Path('fix/projection.lsrk').read_text()]
    for path,name in [('parse/line.lsrk','xcli_p_set'),('parse/output.lsrk','xcli_p_u')]:
        src=Path(path).read_text()
        parts.append(src[src.index('fn '+name+'('):].split('\n\n')[0])
    (w/'projection.lsrk').write_text('\n'.join(parts)+'\n')
    (w/'projection.json').write_text(json.dumps([list(map(list,row)) for row in projection.data(Path('fix/oracle'))]))
    args=[os.environ['LASER'],'build','projection.lsrk','--release','--lean','--target=wasm32','--json']
    for name in ('counts','row','value'):
        args+=['--wasm-export','laser_xcli_fix_'+name]
    result=json.loads(subprocess.check_output(args,cwd=w))
    assert result['ok'] and result['verification_mode']=='lean4'
    subprocess.run(['node','projection.mjs','projection'],cwd=w,check=True)
