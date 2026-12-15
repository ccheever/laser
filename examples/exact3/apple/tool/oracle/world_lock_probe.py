"""Compare the shared Cargo.lock continuation with the original world branch."""
from pathlib import Path
import hashlib
import os
import re
import sys
import tempfile

import compiler_guard
import shared_checks as shared

fixture=shared.root/"shared/world-lock-vectors.tsv"


def harvest():
    source=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/world.rs").read_text()
    start=source.index('    let lock = [app_dir.join("Cargo.lock"), root.join("game/Cargo.lock")]')
    block=source[start:source.index('    Ok((dir.join("Cargo.toml"), world_dirs))',start)]
    main=(shared.root/"oracle/world_lock_probe.rs").read_text()
    shared.work_root.mkdir(exist_ok=True,parents=True)
    with tempfile.TemporaryDirectory(dir=shared.work_root) as tmp:
        folder=Path(tmp)
        (folder/"probe.rs").write_text(main.replace("    // ORIGINAL LOCK BLOCK",block))
        shared.run(folder,["rustc","--edition=2021","probe.rs","-o","probe"])
        return shared.run(folder,["./probe"])


def program(rows):
    body=['from "world_lock.lsrk" import at_world_lock_step']
    for i,(app,game,destination,failed,observed) in enumerate(rows):
        # Replay host facts only. K selects the probe(s), target and copy.
        lines=['', '@export_abi',f'pub fn test_at_world_lock_case_{i}() -> bool:',
               '\tfacets fuel','\tvar words: FixedArray[u32, 3]=fixed_new()',
               '\tvar op: u32=0', '\tvar path: u32=0','\tvar result=false',
               f'\tvar output: u32={ [0,3,4,0][destination] }',
               '\tfor round in 0..<5:',
               '\t\top=at_world_lock_step(action: op, path:, result:, edit words: words.as_mut_slice())',
               '\t\tpath=words[0]',
               f'\t\tif op==0 or op==5: return op=={5 if failed else 0} and output=={observed}',
               '\t\tif op==1 or op==2:',
               '\t\t\tif op!=path: return false',
               f'\t\t\tresult=(path==1 and {str(app==1).lower()}) or (path==2 and {str(game==1).lower()})',
               '\t\telse if op==3:',
               '\t\t\tif path!=3: return false',
               f'\t\t\tresult={str(destination in (1,2)).lower()}',
               '\t\telse if op==4:',
               '\t\t\tif (path!=1 and path!=2) or output!=0: return false',
               f'\t\t\tresult={str(destination!=3).lower()}',
               '\t\t\tif result: output=path',
               '\t\telse: return false','\treturn false']
        body.extend(lines)
    return "\n".join(body)+"\n"


def verify(compare=False):
    pin=compiler_guard.identity()
    shared.configure("world_lock")
    folder=shared.work_root/"world_lock_vectors"
    shared.prepare(folder)
    raw=fixture.read_text()
    if compare:
        assert harvest()==raw,"world lock observations changed"
    rows=[tuple(map(int,line.split("\t"))) for line in raw.splitlines()]
    assert len(rows)==36 and len(set(row[:3] for row in rows))==36
    source=program(rows)
    (folder/"lock_cases.lsrk").write_text(source)
    native=shared.run(folder,[shared.env["LASER"],"test","lock_cases.lsrk"])
    assert f"{len(rows)}/{len(rows)} passed" in native and "3-arm parity" in native
    log=shared.run(folder,[shared.env["LASER"],"build","lock_cases.lsrk","--release","--lean",
                           "--target=wasm32","-o","lock_cases.wasm"])
    a,n=map(int,re.search(r"LEAN (\d+)/(\d+)",log).groups())
    shared.run(folder,["node",shared.root/"oracle/wasm.js","lock_cases.wasm",str(len(rows))])
    compiler_guard.verify(pin)
    return dict(native=len(rows),wasm=len(rows),wasm_lean=dict(approved=a,residual=n-a),
                rust_reference=compare,sha256=hashlib.sha256(raw.encode()).hexdigest())


if __name__=="__main__":
    if sys.argv[1:]==["harvest"]:
        fixture.write_text(harvest())
    print(verify(True))
