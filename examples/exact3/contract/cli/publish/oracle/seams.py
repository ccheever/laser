"""Stage imports by reference. No generated K or Rust tree is needed."""
import os,re,shutil,subprocess,sys,tempfile
from pathlib import Path

def stage(root,dest):
    shared=Path(os.environ.get('PUBLISH_SHARED',root.parent/'shared'))
    code=(root/'publish_seams.lsrk').read_text()
    for name in re.findall(r'^from "(.*?)" import',code,re.M):
        target=(shared.parent if name=='shared.lsrk' else shared)/name
        path=dest/name
        path.unlink(missing_ok=True)
        os.link(target,path)
    (dest/'publish_seams.lsrk').write_text(code)
    (dest/'seam_replay.lsrk').write_text(code+'\n'+(root/'oracle/seam_cases.lsrk').read_text())

def build(root,work,laser,run,results):
    stage(root,work)
    run(1,'shared_native',[laser,'build','publish_seams.lsrk','--release','--lean','--symbol-prefix','cli_pub_seam_','--emit-abi','seam_abi','--static-lib','libseams.a'])
    run(2,'shared_replay',[laser,'test','seam_replay.lsrk'])
    names=re.findall(r'^pub fn (test_cli_publish_\w+)\(',(work/'seam_replay.lsrk').read_text(),re.M)
    assert results['rungs']['2'][-1]['passed']==len(names)>0
    exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
    run(1,'shared_wasm',[laser,'build','seam_replay.lsrk','--release','--lean','--target=wasm32',*exports,'-o','seams.wasm'])
    s=run(2,'shared_node',['node',root/'oracle/wasm.js','seams.wasm'])
    assert int(s.split()[-1])==len(names)
    results['rungs']['2'][-1]['passed']=len(names)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        stage(Path.cwd(),Path(d))
        raise SystemExit(subprocess.call([os.environ['LASER'],'test','seam_replay.lsrk'],cwd=d))
