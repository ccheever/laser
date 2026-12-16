"""Attribute completed K calls to individual unmodified Rust cases, including worker threads."""
import json
import os
from pathlib import Path
import re
import shutil


def exercise(work,tree,cargo,run,inspect=False):
    specs={}
    for manifest in sorted(Path(".").glob("*/oracle/cases.json")):
        for file,info in json.loads(manifest.read_text()).items():
            assert file not in specs
            specs[file]=info
    saved={}
    traced=work/"test-bindings"
    traced.mkdir(exist_ok=True)
    for path in (work/"abi").glob("*.rs"):
        def trace(match):
            body,name=match.group(0),match.group(1)
            anchor="LaserError::from_status(st)?;"
            assert body.count(anchor)==1
            # Each process runs just one case. One write per entry avoids
            # logging inside hot loops and covers unnamed worker threads too.
            return body.replace(anchor,anchor+f'''
    static FIRST: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
    if FIRST.swap(false,std::sync::atomic::Ordering::Relaxed) {{
        std::io::Write::write_all(&mut std::io::stderr(), b"\\nGM_OK {name}\\n").unwrap();
    }}''')
        code=re.sub(r"(?ms)^pub fn (gm_\w+)\([^\n]+? -> Result<.*?^}",trace,path.read_text())
        (traced/path.name).write_text(code)
    for path in (tree/"metal/src").rglob("*.rs"):
        text=path.read_text()
        if 'env!("GM_WORK"), "/abi/' in text:
            saved[path]=text
            path.write_text(text.replace('env!("GM_WORK"), "/abi/', 'env!("GM_WORK"), "/test-bindings/'))
    hits={}
    try:
        targets=set(s["target"] for s in specs.values())
        opts=[]
        for target in sorted(targets):
            opts+=["--lib"] if target=="lib" else ["--test",target]
        result=run(cargo(tree,*opts,"--no-run","--message-format=json"),"case-artifacts.log")
        binaries={}
        for line in result.splitlines():
            if not line.startswith("{"): continue
            record=json.loads(line)
            if record.get("reason")!="compiler-artifact" or not record.get("executable"): continue
            target=record["target"]
            if "lib" in target["kind"] and target["name"]=="exact_gpu_metal":
                binaries["lib"]=record["executable"]
            elif "test" in target["kind"]:
                binaries[target["name"]]=record["executable"]
        assert targets<=binaries.keys(),binaries
        for file,info in specs.items():
            src=tree/"metal"/file
            assert src.read_bytes()==Path(os.environ["RUST_TREE"],"gpu/metal",file).read_bytes()
            text=src.read_text()
            names=re.findall(r"(?m)^#\[test\]\n(?:#\[.*\]\n)*fn (\w+)\(",text)
            assert len(names)==text.count("#[test]")==len(set(names)) and names,file
            assert set(info["require"])<=set(names)
            hits[file]={}
            for name in names:
                full=info["prefix"]+name
                log=run([binaries[info["target"]],"--exact",full,"--nocapture"],"run-"+full+".log")
                assert "test result: ok. 1 passed;" in log and full in log,full
                calls=sorted(set(re.findall(r"(?m)^GM_OK (gm_\w+)$",log)))
                need=info["require"].get(name,info["default"])
                if inspect:
                    print(file,full,calls,flush=True)
                else:
                    assert need and all(set(names.split("|")) & set(calls) for names in need),(full,need,calls)
                hits[file][name]=calls
    finally:
        for path,text in saved.items():
            path.write_text(text)
    return hits
