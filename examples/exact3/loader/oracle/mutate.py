"""Join the transitive K dependencies of each focused test in the trial copy."""
import os, re, sys, tempfile, subprocess
from pathlib import Path
from join import join
from edges import edges

def focus(paths, suite):
    parts = {}
    pattern = r"(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)"
    source = join(paths)+"\n"+edges(suite)
    headers = list(re.finditer(pattern,source))
    for i, h in enumerate(headers):
        end = headers[i+1].start() if i+1<len(headers) else len(source)
        parts[h[1]] = source[h.start():end]
    needed = {n for n in parts if n.startswith("test_loader_")}
    assert needed
    todo = list(needed)
    while todo:
        key = todo.pop()
        for name in re.findall(r"\b\w+\b",parts[key]):
            if name in parts and name not in needed:
                needed.add(name)
                todo.append(name)
    return "\n".join(s for n,s in parts.items() if n in needed)

name = Path(sys.argv[1]).stem
if name == 'types': name='url'
launch = name in ("launch","top")
paths = Path("launch_modules" if launch else "modules").read_text().split()
if name == 'exls': paths.append('oracle/round.lsrk')
if name == 'loaded': paths.append("oracle/history.lsrk")
if name == "core": paths += ["oracle/leases.lsrk","oracle/boundaries/driver.lsrk"]
paths += [f'oracle/boundaries/{name}.lsrk']
with tempfile.TemporaryDirectory() as work:
    src = Path(work)/"trial.lsrk"
    source=focus(paths, name)
    if name == "exls":
        assert source.count("EXLS_OVERSIZE_VECTOR")==1
        source=source.replace("EXLS_OVERSIZE_VECTOR","x"*65537)
    src.write_text(source.expandtabs(2) if launch else source)
    wasm = src.with_suffix(".wasm")
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--wasm-ld-arg','-zstack-size=524288','--lean','-o',wasm],check=True)
    subprocess.run(['node','oracle/wasm.mjs',wasm],check=True,timeout=8)
