"""Stage the lead's typed publication modules and the original driver."""
from pathlib import Path
import os,re,runpy,subprocess,tempfile

def stage(root,work):
    shared=Path(os.environ.get('PUBLISH_SHARED',root.parent/'shared'))
    runpy.run_path(str(shared/'oracle/stage_publish.py'))['stage_publish'](shared.parent,work)
    code=(root/'publish_store.lsrk').read_text()
    for name in re.findall(r'^from "(.*?)" import',code,re.M):
        link=work/name
        link.unlink(missing_ok=True)
        os.link(shared/name,link)
    (work/'publish_store.lsrk').write_text(code)
    (work/'store_replay.lsrk').write_text(code+'\n'+(root/'oracle/store_cases.lsrk').read_text())

def build(root,work,laser,run,results):
    stage(root,work)
    run(1,'store_native',[laser,'build','publish_store.lsrk','--release','--lean','--symbol-prefix','cli_pub_store_','--emit-abi','store_abi','--static-lib','libstore.a'])
    run(2,'store_replay',[laser,'test','store_replay.lsrk'])
    names=re.findall(r'^pub fn (test_cli_publish_\w+)\(',(work/'store_replay.lsrk').read_text(),re.M)
    assert results['rungs']['2'][-1]['passed']==len(names)>0
    exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
    run(1,'store_wasm',[laser,'build','store_replay.lsrk','--release','--lean','--target=wasm32',*exports,'-o','store.wasm'])
    output=run(2,'store_node',['node',root/'oracle/wasm.js','store.wasm'])
    assert int(output.split()[-1])==len(names)
    results['rungs']['2'][-1]['passed']=len(names)

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as temp:
        stage(Path.cwd(),Path(temp))
        raise SystemExit(subprocess.call([os.environ['LASER'],'test','store_replay.lsrk'],cwd=temp))
