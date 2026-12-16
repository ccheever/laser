"""Build the access owner with the published sibling modules in scratch."""
from pathlib import Path
import hashlib,json,re,shutil,csv
def names():
    return Path('owner/order.txt').read_text().splitlines()

def join(folder,program,additional=""):
    from collections import defaultdict
    imports=defaultdict(list)
    body=[]
    for src in [program,*[(Path('owner')/f).read_text() for f in names()],additional]:
        for line in src.splitlines():
            if line.startswith("from "):
                key,values=line.split(" import ")
                for v in values.split(", "):
                    if v not in imports[key]:imports[key].append(v)
            else:body.append(line)
    header=[]
    for key,vals in imports.items():
        name=key.split('"')[1]
        src=Path("../shared.lsrk") if name=="shared.lsrk" else Path("../shared")/name
        shutil.copyfile(src,folder/name)
        header.append(key+" import "+", ".join(vals))
    return "\n".join(header+body)+"\n"

def guards():
    return Path("oracle/expanded_guards.lsrk").read_text()+"\n"+Path("oracle/owner_guards.lsrk").read_text()

def trials(S,run,commands,program,force=False):
    """Sweep the separately linked owner whose source or own cases changed."""
    import os
    from mutation import prepare
    path=Path("oracle/owner-campaign.json")
    saved=json.loads(path.read_text()) if path.exists() else {}
    for name in names():
        src=Path("owner")/name
        body=src.read_text()
        entries=re.findall(r"@export_abi\npub fn (gv_\w+)",body)
        cases="".join(line for line in Path("oracle/expanded-vectors").read_text().splitlines(True) if json.loads(line)[0] in entries)
        gs=Path("oracle/owner_guards.lsrk").read_text().split("pub fn test_")
        tests="".join("pub fn test_"+t for t in gs[1:] if any(e+"(" in t for e in entries))
        imports="".join((S/f).read_text() for f in re.findall(r'from "(.+?\.lsrk)" import',body))
        assert cases and tests
        digest=hashlib.sha256((body+cases+tests+imports).encode()).hexdigest()
        if not force and saved.get(name,{}).get("inputs")==digest:continue
        start=len(commands)
        root=S/("owner_"+src.stem)
        root.mkdir(exist_ok=True)
        for f in re.findall(r'from "(.+?\.lsrk)" import',program):
            shutil.copyfile(S/f,root/f)
        shutil.copyfile(src,root/name)
        normal="\n".join(line for line in body.splitlines() if not line.startswith("from "))+"\n"
        assert program.count(normal)==1
        prefix,suffix=program.split(normal)
        # Small mutation units link only the dependencies they call.
        if name=="dispatch.lsrk":
            hazard=Path("hazards.lsrk").read_text()
            prefix="\n".join(l for l in hazard.splitlines() if l.startswith("const GV_ACCESS_"))+"\n"+hazard[hazard.index("@export_abi\npub fn gv_access_flush"):]
            suffix=""
        if name in ("retire.lsrk","pools.lsrk"):
            prefix="\n".join(l for l in body.splitlines() if l.startswith("from "))+"\n"
            suffix=""
        if name=="barriers.lsrk":
            prefix="\n".join(l for l in body.splitlines() if l.startswith("from "))+"\n"+Path("access.lsrk").read_text()+"\n"+Path("legacy.lsrk").read_text()
            suffix=""
        if name=="staging.lsrk":
            tables=Path("transfer.lsrk").read_text().split("@export_abi")[0]
            prefix="\n".join(l for l in body.splitlines() if l.startswith("from "))+"\n"+tables
            suffix=""
        (root/"prefix").write_text(prefix)
        (root/"suffix").write_text(suffix)
        folder=root/"oracle"
        folder.mkdir(exist_ok=True)
        (folder/"expanded-vectors").write_text(cases)
        (folder/"expanded_guards.lsrk").write_text(tests)
        (root/"abi").mkdir(exist_ok=True)
        shutil.copytree(S/"abi",root/"abi",dirs_exist_ok=True)
        cwd=Path.cwd()
        try:
            os.chdir(root)
            prepare(root,run)
        finally:os.chdir(cwd)
        command=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
                 '{ cat prefix; sed \'/^from /d\' '+name+'; cat suffix guards; } > mutated.lsrk && '
                 '"$LASER" build mutated.lsrk --release --lean --static-lib libmut.a && cc sweep.o libmut.a -lm -o compare && ./compare')
        table=S/(src.stem+".tsv")
        table.unlink(missing_ok=True)
        run(["kmutate",root/name,"--root",root,"--jobs","2","--timeout","120","--run",command,"--out",table],"mutate-"+src.stem,(0,1))
        with table.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        survivors=[r for r in rows if r["result"]!="refused"]
        assert rows
        print(name,len(rows),survivors,flush=True)
        saved[name]=dict(inputs=digest,compiler=os.environ["K_PIN"],commands=commands[start:],total=len(rows),refused=len(rows)-len(survivors),survivors=survivors)
        path.write_text(json.dumps(saved,indent=2)+"\n")
    return {f:saved[f] for f in names()}

def original(files,S,run,commands,program,saved,force):
    """Reuse the original six-file campaign for its identical projection."""
    import os
    from mutation import prepare
    inputs=saved["verified_sources"]
    exports=set(re.findall(r"@export_abi\npub fn (gv_\w+)","\n".join(Path(f).read_text() for f in files)))
    rows=b"".join(row for row in Path("oracle/expanded-vectors").read_bytes().splitlines(True) if json.loads(row)[0] in exports)
    current={name:hashlib.sha256(rows if name=="oracle/expanded-vectors" else Path(name).read_bytes()).hexdigest() for name in inputs}
    keys=[*files,"../shared.lsrk","oracle/expanded-vectors","oracle/expanded_guards.lsrk","oracle/mutation.py"]
    assert hashlib.sha256(b"".join(bytes.fromhex(inputs[k]) for k in keys)).hexdigest()==saved["inputs"]
    changed=[k for k in keys if current[k]!=inputs[k]]
    pending=files if force or any(k not in files for k in changed) else changed
    if not pending:return saved["files"]
    root=S/"original"
    root.mkdir(exist_ok=True)
    (root/"oracle").mkdir(exist_ok=True)
    (root/"oracle/expanded-vectors").write_bytes(rows)
    shutil.copyfile("oracle/expanded_guards.lsrk",root/"oracle/expanded_guards.lsrk")
    shutil.copytree(S/"abi",root/"abi",dirs_exist_ok=True)
    cwd=Path.cwd()
    try:
        os.chdir(root)
        prepare(root,run)
    finally:os.chdir(cwd)
    for name in pending:
        for f in files:shutil.copyfile(f,root/f)
        shutil.copyfile("../shared.lsrk",root/"shared.lsrk")
        cmd=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+
             ' '.join(files)+' guards > mutated.lsrk && "$LASER" build mutated.lsrk --release --lean --static-lib libmut.a && cc sweep.o libmut.a -lm -o compare && ./compare')
        table=S/(name+".tsv")
        table.unlink(missing_ok=True)
        run(["kmutate",root/name,"--root",root,"--jobs","2","--timeout","120","--run",cmd,"--out",table],"mutate-"+name,(0,1))
        with table.open() as f: changes=list(csv.DictReader(f,delimiter="\t"))
        survivors=[r for r in changes if r["result"]!="refused"]
        assert changes
        saved["files"][name]=dict(total=len(changes),refused=len(changes)-len(survivors),survivors=survivors,command=commands[-1],compiler=os.environ["K_PIN"])
    saved["verified_sources"]=current
    saved["inputs"]=hashlib.sha256(b"".join(bytes.fromhex(current[k]) for k in keys)).hexdigest()
    Path("oracle/campaign.json").write_text(json.dumps(saved,indent=2)+"\n")
    return saved["files"]
