"""Small wasm replay used by kmutate, with one disjoint work area per file."""
from check import *
import tempfile

def compile_suite(path,source,tests):
    suite=tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (path/'wasm.lsrk').write_text(source+suite)
    exports=re.findall(r'pub fn (test_cl_\w+)',suite)
    cmd=[laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',
         *[x for f in exports for x in ('--wasm-export','laser_'+f)]]
    run(cmd,'wasm_'+path.name,path)
    return ['node',oracle/'wasm.js',str(len(exports))]

if __name__=='__main__':
    tests,_=replay((oracle/'vectors.tsv').read_text())
    with tempfile.TemporaryDirectory(dir=work) as d:
        path=Path(d)
        stage(path)
        cmd=compile_suite(path,joined(),tests)
        subprocess.run(cmd,cwd=path,check=True)
