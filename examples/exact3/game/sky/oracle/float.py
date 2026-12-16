"""Use the linked public validator and copy the entire private encoder verbatim."""
from pathlib import Path as P
import json,os,subprocess,sys
out=P(os.environ['CARGO_TARGET_DIR'])/'port-sky'
src=(P(os.environ['RUST_TREE'])/'game/sky/src/sky.rs').read_text()
a=src.index('    fn encode(')
b=src.index('\n    }',a)+6
probe=out/'float.rs'
probe.write_text('''use exact_game_sky::StormSky;
const PAYLOAD_BYTES:usize=256;
trait Original {fn encode(&self)->[u8;PAYLOAD_BYTES];}
impl Original for StormSky {
'''+src[a:b]+'\n}\n'+P('oracle/float.rs').read_text())
dirs=set()
for line in P(sys.argv[1]).read_text().splitlines():
    if not line.startswith('{'):continue
    row=json.loads(line)
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
        if f.endswith('.rlib') and row['target']['name']=='exact_game_sky':sky=f
lib=out/'libfloat_k.rlib'
subprocess.run(['rustc','--edition=2021','--crate-name','float_k','--crate-type=rlib',out/'abi/sky.rs','-L','native='+str(out),'-l','static=sky','-o',lib],check=True)
args=['rustc','--edition=2021','-O',probe,'--extern','k='+str(lib),'--extern','exact_game_sky='+sky,'-o',out/'floats']
for dr in sorted(dirs):args+=['-L','dependency='+str(dr)]
subprocess.run(args,check=True)
subprocess.run([out/'floats',*sys.argv[2:]],check=True)
