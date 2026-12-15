from pathlib import Path
import tempfile,subprocess,os,sys
from source import source
import maps,trace,re,shutil

def literal(values,width=1):
    return 'b"'+''.join('\\x%02x'%x for v in values for x in v.to_bytes(width,'little'))+'"'

def main(name):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        path=Path(d)
        s=source()
        if name in ['index','readers','roots','owner']:
            tests=maps.suite(literal)
            s=s[:s.index('record CpRowsChain:')]+s[s.index('record CoreColumnRead:'):s.index('// Plan the transfer')]
        else:
            tests=trace.suite(literal,name)
            spec=Path('oracle/decisions.lsrk').read_text()
            tests+=re.search(r'pub fn test_cp_rows_'+name+r'\(.*?(?=\npub fn|\Z)',spec,re.S)[0]
            base=s[:s.index('record CpRowsChain:')]
            if name=='append':
                s=base+'\n'.join(Path(p).read_text() for p in ['vendor/data/projection.lsrk','vendor/regions/delivered.lsrk','append.lsrk'])
            elif name=='remade':
                s=base+s[s.index('fn cp_rows_pair'):s.index('fn cp_rows_blank')]+Path('remade.lsrk').read_text()
            else:
                s=s[:s.index('record CoreColumnRead:')]+Path('install.lsrk').read_text()+Path('turn.lsrk').read_text()
        if name=='owner':
            (path/'store.lsrk').write_text(s+Path('owner.lsrk').read_text())
            shutil.copy('oracle/adapter/audit.rs',path)
            subprocess.run([os.environ['LASER'],'build','store.lsrk','--release','--lean','--owner','CpRowsIndex','--emit-abi','abi','--static-lib','abi/librowstore.a'],cwd=d,check=True)
            subprocess.run(['rustc','--edition=2021','audit.rs','-L','abi','-lstatic=rowstore'],cwd=d,check=True)
            subprocess.run(['./audit'],cwd=d,check=True,timeout=8)
            return
        (path/'test.lsrk').write_text(s+tests)
        subprocess.run([os.environ['LASER'],'build','test.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm'],cwd=d,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve()],cwd=d,check=True,timeout=8)
if __name__=='__main__':main(sys.argv[1])
