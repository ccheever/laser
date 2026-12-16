"""Run kmutate on each individual file against its recorded Rust vectors."""
import os, sys, subprocess, re, shutil
from pathlib import Path

folder=Path(__file__).resolve().parent
root=folder.parent
tmp=Path(os.environ["TMPDIR"])
owners={"owner":("direction","TeDirectionOwner"),"css_owner":("css","TeCssOwner")}
groups={"bidi":"classes paragraph","sequence":"seq paragraph","visual":"visual",
        "embedding":"embedding paragraph","paragraph":"paragraph","css":"css tailor",
        "tailor":"tailor","stream":"tailor","project":"projection"}

def campaign(key,limit):
    base=tmp/"mutations"/key
    local=base/"root"
    local.mkdir(parents=True,exist_ok=True)
    file=root/(key+".lsrk")
    shutil.copy(file,local/file.name)
    import runpy,gzip
    sys.path.insert(0,str(root.parent/"oracle"))
    from groups import fragment as read, members, here
    import section
    section.folder=folder
    plan=runpy.run_path(str(folder/"stage.py"))
    source="\n".join(read(here/p) for p in plan["support"])+"\n"+"\n".join(read(p) for p in members("bidi"))
    if key in owners:
        source=re.sub(r"^@export_abi\n","",source,flags=re.M).replace("pub fn ","fn ")+"\n"+file.read_text()
        tags=["paragraph","visual"] if key=="owner" else ["tailor"]
    else:
        tags=groups[key].split()
    for tag in tags:
        (base/(tag+".bin")).write_bytes(gzip.decompress((folder/"vectors"/(tag+".bin.gz")).read_bytes()))
    if key not in owners:
        section.scratch=base
        source+="\n"+section.replay(dict(probes=tags))[0]
    fragment=re.sub(r'^from .+$','',file.read_text(),flags=re.M).strip()
    assert source.count(fragment)==1
    before,after=source.split(fragment)
    (base/"before").write_text(before)
    pieces=after.split("\n@export_abi\nfn test_te_")
    # Keep private-state checks and the full vector groups for this file.
    rest=pieces[0]
    for piece in pieces[1:]:
        tag=piece.split("_")[0]
        if not re.match(r"^\w+_\d+\(",piece) or tag in groups[key].split():
            rest+="\n@export_abi\nfn test_te_"+piece
    (base/"after").write_text(rest)
    env=dict(os.environ,TE_BASE=str(base),TE_SOURCE=file.name,TE_DRIVER=str(Path(__file__).resolve()))
    cmd='python3 "$TE_DRIVER" --probe'
    if os.environ.get("LANE_ROOT"): cmd='source "$LANE_ROOT/lane-env.sh" && '+cmd
    return subprocess.call(["kmutate",local/file.name,"--root",local,"--fast",cmd+" fast","--run",cmd,
        "--max",limit,"--jobs","2","--timeout","120","--out",base/"results.tsv"],env=env)

if __name__=="__main__":
    if sys.argv[1]=="--probe":
        fast=len(sys.argv)>2
        base=Path(os.environ["TE_BASE"])
        fragment=re.sub(r'^from .+$','',Path(os.environ["TE_SOURCE"]).read_text(),flags=re.M)
        Path("unit.lsrk").write_text((base/"before").read_text()+fragment+(base/"after").read_text())
        key=Path(os.environ["TE_SOURCE"]).stem
        if key in owners:
            cfg,name=owners[key]
            unit="te_"+cfg
            Path("unit.lsrk").rename(unit+".lsrk")
            for vector in base.glob("*.bin"):
                shutil.copy(vector,vector.name)
            env=dict(os.environ,TMPDIR=str(Path.cwd()))
            subprocess.run([env["LASER"],"build",unit+".lsrk","--owner",name,"--lean","--dev" if fast else "--release",
                "--emit-abi",unit,"--static-lib","lib"+unit+".a"],env=env,check=True)
            subprocess.run(["rustc","--edition=2021","--cfg",cfg,*([] if fast else ["-O"]),"-L","native=.","-l","static="+unit,
                folder/"owners.rs","-o","compare"],env=env,check=True)
            sys.exit(subprocess.call(["./compare"],env=env))
        if fast:
            subprocess.run([os.environ["LASER"],"build","unit.lsrk","--target=wasm32","--dev","--lean","-o","replay.wasm"],check=True)
            sys.exit(subprocess.call(["node",folder/"wasm.mjs"]))
        sys.exit(subprocess.call([os.environ["LASER"],"test","unit.lsrk","--target=native64","--json"]))
    assert 0<int(sys.argv[1])<=40 and sys.argv[2:]
    for key in sys.argv[2:]:
        if campaign(key,sys.argv[1]): sys.exit(key)
