from pathlib import Path
import tempfile,subprocess,os,sys
from source import source
import maps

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
            tests=Path('oracle/decisions.lsrk').read_text()
        (path/'test.lsrk').write_text(s+tests)
        subprocess.run([os.environ['LASER'],'build','test.lsrk','--release','--lean','--target=wasm32','--wasm-ld-arg','-zstack-size=2097152','-o','suite.wasm'],cwd=d,check=True)
        subprocess.run(['node',Path('oracle/wasm.js').resolve()],cwd=d,check=True,timeout=8)
if __name__=='__main__':main(sys.argv[1])
