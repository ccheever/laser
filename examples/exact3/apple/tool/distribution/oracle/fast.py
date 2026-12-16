"""Fixed Rust vectors only. Run inside kmutate's isolated copy."""
import json, os, subprocess, tempfile
from pathlib import Path
from cases import build_cases, count_tests
from cases import replay, private, archives
from join import join
laser=os.environ["LASER"]
work=Path(os.environ["TMPDIR"])

def cases():
    yield from replay(json.loads(Path("oracle/assets.json").read_text()))
    extra=json.loads(Path("oracle/private.json").read_text())
    yield from private(extra)
    yield from archives(extra)
    yield from build_cases(extra)

def main():
    tests=list(cases())
    source=join()+"".join(tests).replace("pub fn test_","@export_abi\npub fn test_")
    with tempfile.TemporaryDirectory(dir=work) as temp:
        path=Path(temp)/"suite.lsrk"
        path.write_text(source)
        wasm=path.with_suffix(".wasm")
        subprocess.run([laser,"build",path,"--lean","--release","--target=wasm32","-o",wasm],check=True)
        subprocess.run(["node","oracle/wasm.js",wasm,str(count_tests(tests))],check=True,timeout=6)

if __name__=="__main__": main()
