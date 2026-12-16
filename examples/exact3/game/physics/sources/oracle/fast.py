"""Replay only the affected module in a kmutate copy. No Cargo or Rust tree."""
from pathlib import Path
import subprocess, os, sys, tempfile
from join import joined, right_tie
from vectors import align

root=Path(__file__).resolve().parent
os.chdir(root.parent)
stage=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'fast'
stage.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(dir=stage) as tmp:
    d=Path(tmp)
    (d/'rows.lsrk').write_bytes(Path('rows.lsrk').read_bytes())
    text=joined()
    if sys.argv[1]=='windows':
        data=(root/'windows.bin').read_bytes()+align((root/'zero.bin').read_bytes(),right_tie())
        (d/'vectors.bin').write_bytes(data)
        node=['node',root/'wasm.js','vectors.bin']
        out='ps.wasm'
    else:
        # Fixed assertions for an individual non-window module.
        import re
        cases=(root/'extra'/(sys.argv[1]+'.lsrk')).read_text()
        names=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',cases,re.M)
        assert names
        text+=cases+'\n@export_abi\npub fn ps_all() -> u32:\n\tfacets fuel\n'
        for i,name in enumerate(names,1):
            text+=f'\tif not {name}(): return {i}\n'
        text+='\treturn 0\n'
        node=['node',root/'suite.js']
        out='suite.wasm'
    (d/'ps.lsrk').write_text(text)
    subprocess.run([os.environ['LASER'],'build','ps.lsrk','--release','--lean',
                    '--target=wasm32','-o',out],cwd=d,check=True,stdout=subprocess.DEVNULL)
    output=subprocess.check_output(node,cwd=d,text=True)
    if sys.argv[1]!='windows' and int(output):
        sys.exit('Failed '+names[int(output)-1])
    print(output.strip())
