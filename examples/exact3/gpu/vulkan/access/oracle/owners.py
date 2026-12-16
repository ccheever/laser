"""Build the access owner with the published sibling modules in scratch."""
from pathlib import Path
import hashlib,json,re,shutil,csv
def names():
    return [f.removeprefix("owner/") for f in Path("join.txt").read_text().splitlines()
            if f.startswith("owner/")]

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
    return Path("oracle/expanded_guards.lsrk").read_text()+"\n"+Path("oracle/owner_guards.lsrk").read_text()+"\n"+Path("oracle/charge_guard.lsrk").read_text()

def dispatch_prefix(hazard):
    # The dispatch sweep links only the constants and flush routine.
    return ("\n".join(l for l in hazard.splitlines() if l.startswith("const GV_ACCESS_"))+"\n"
            +hazard[hazard.index("@export_abi\npub fn gv_access_flush"):])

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
        row=saved.get(name,{})
        if not force and row.get("inputs")==digest and row.get("stamp")==fingerprint(name,row["compiler"],digest,True):
            continue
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
            prefix=dispatch_prefix(Path("hazards.lsrk").read_text())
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
        sweep(root,name,command,run,table)
        with table.open() as f: rows=list(csv.DictReader(f,delimiter="\t"))
        survivors=[r for r in rows if r["result"]!="refused"]
        assert rows
        print(name,len(rows),survivors,flush=True)
        saved[name]=dict(inputs=digest,compiler=os.environ["K_PIN"],commands=commands[start:],total=len(rows),refused=len(rows)-len(survivors),survivors=survivors)
        saved[name]["stamp"]=fingerprint(name,os.environ["K_PIN"],digest,True)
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
    pending=list(files) if force else []
    for name in files:
        row=saved["files"][name]
        pin=row.get("compiler",saved["compiler"])
        projection=kernel_cases(name,rows)
        if row.get("cases")!=projection and name not in pending:
            pending.append(name)
        if row.get("stamp")!=fingerprint(name,pin,current[name],False) and name not in pending:
            pending.append(name)
    if not pending:return saved["files"]
    root=S/"original"
    root.mkdir(exist_ok=True)
    (root/"oracle").mkdir(exist_ok=True)
    (root/"oracle/expanded-vectors").write_bytes(rows)
    shutil.copytree(S/"abi",root/"abi",dirs_exist_ok=True)
    for name in pending:
        checks=Path("oracle/expanded_guards.lsrk").read_text()
        if name=="transfer.lsrk":
            checks+="\n"+Path("oracle/charge_guard.lsrk").read_text()
        (root/"oracle/expanded_guards.lsrk").write_text(checks)
        cwd=Path.cwd()
        try:
            os.chdir(root)
            prepare(root,run)
        finally:os.chdir(cwd)
        for f in files:shutil.copyfile(f,root/f)
        shutil.copyfile("../shared.lsrk",root/"shared.lsrk")
        cmd=('if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; cat '+
             ' '.join(files)+' guards > mutated.lsrk && "$LASER" build mutated.lsrk --release --lean --static-lib libmut.a && cc sweep.o libmut.a -lm -o compare && ./compare')
        table=S/(name+".tsv")
        table.unlink(missing_ok=True)
        sweep(root,name,cmd,run,table)
        with table.open() as f: changes=list(csv.DictReader(f,delimiter="\t"))
        survivors=[r for r in changes if r["result"]!="refused"]
        assert changes
        saved["files"][name]=dict(total=len(changes),refused=len(changes)-len(survivors),survivors=survivors,command=commands[-1],compiler=os.environ["K_PIN"])
        saved["files"][name]["cases"]=kernel_cases(name,rows)
        saved["files"][name]["stamp"]=fingerprint(name,os.environ["K_PIN"],current[name],False)
    saved["verified_sources"]=current
    saved["inputs"]=hashlib.sha256(b"".join(bytes.fromhex(current[k]) for k in keys)).hexdigest()
    Path("oracle/campaign.json").write_text(json.dumps(saved,indent=2)+"\n")
    return saved["files"]

def fingerprint(name, pin, digest, owner):
    # The historical vector/guard digests are retained. Also bind the tool
    # and shared inputs to the compiler that actually performed the sweep.
    h=hashlib.sha256()
    for part in (name, pin, digest):
        h.update(part.encode()+b"\0")
    deps=[Path("oracle/mutation.py"),Path("../shared.lsrk")]
    if owner:
        if name=="dispatch.lsrk":
            h.update(dispatch_prefix(Path("hazards.lsrk").read_text()).encode())
        if name=="barriers.lsrk": deps.extend([Path("access.lsrk"),Path("legacy.lsrk")])
        if name=="staging.lsrk":
            h.update(Path("transfer.lsrk").read_bytes().split(b"@export_abi")[0])
    elif name=="transfer.lsrk":
        deps.append(Path("oracle/charge_guard.lsrk"))
    for source in deps:
        h.update(hashlib.sha256(source.read_bytes()).digest())
    return h.hexdigest()

def sweep(root, name, command, run, table):
    # Link only the selected entry points' fixed cases in the first
    # comparison. Keep the complete driver for the second pass.
    labels=set(re.findall(r"@export_abi\npub fn (gv_\w+)",(root/name).read_text()))
    chunks=(root/"sweep.c").read_text().split("\n{\n")
    selected=[chunks[0]]
    for block in chunks[1:]:
        test=block.split("\n}",1)[0]
        if re.search(r"if\(laser_(gv_\w+)\(",test)[1] in labels:
            selected.append(test+"\n}")
    assert len(selected)>1
    (root/"fast.c").write_text("\n{\n".join(selected)+"\nreturn 0;}\n")
    run(["cc","-std=c11","-I",root/"abi","-c",root/"fast.c","-o",root/"fast.o"],"fast-"+name)
    fast=command.replace("cc sweep.o","cc fast.o")
    assert fast!=command
    run(["kmutate",root/name,"--root",root,"--jobs","2","--max","40","--timeout","120",
         "--fast",fast,"--run",command,"--out",table],"mutate-"+name,(0,1))



def kernel_cases(name, rows):
    """Fingerprint this file's actual guard and vector projection."""
    labels=set(re.findall(r"@export_abi\npub fn (gv_\w+)",Path(name).read_text()))
    h=hashlib.sha256()
    for line in rows.splitlines(True):
        if json.loads(line)[0] in labels:
            h.update(line)
    for test in Path("oracle/expanded_guards.lsrk").read_text().split("pub fn test_")[1:]:
        if any(f+"(" in test for f in labels):
            h.update(test.encode())
    return h.hexdigest()
