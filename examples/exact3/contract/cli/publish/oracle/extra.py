"""Additional fixed vectors discovered in a module's own sweep."""
from mutant import focused,source,replay,root,work,laser
from pathlib import Path
import re,sys,tempfile,subprocess,resource

def extra(module):
    return (root/'oracle'/(module+'_cases.lsrk')).read_text()

def build(run,results):
    from join import sources
    cases='\n'.join(extra(m) for m in sources if (root/'oracle'/(m+'_cases.lsrk')).exists())
    names=re.findall(r'^pub fn (test_cli_publish_\w+)\(',cases,re.M)
    (work/'extra.lsrk').write_text(source(root)+'\n'+cases)
    run(2,'extra_replay',[laser,'test','extra.lsrk'])
    assert results['rungs']['2'][-1]['passed']==len(names)>0
    exports=[arg for name in names for arg in ['--wasm-export','laser_'+name]]
    run(1,'extra_wasm',[laser,'build','extra.lsrk','--release','--lean','--target=wasm32',*exports,'-o','extra.wasm'])
    output=run(2,'extra_node',['node',root/'oracle/wasm.js','extra.wasm'])
    assert int(output.split()[-1])==len(names)
    results['rungs']['2'][-1]['passed']=len(names)

if __name__=='__main__':
    module=sys.argv[1]
    resource.setrlimit(resource.RLIMIT_CPU,(25,26))
    with tempfile.TemporaryDirectory(dir=work) as d:
        p=Path(d)/'mutated.lsrk'
        code=source(root)+'\n'+replay()+'\n'+extra(module)
        p.write_text(focused(code,module) if sys.argv[2:] else code)
        raise SystemExit(subprocess.call([laser,'test',p]))
