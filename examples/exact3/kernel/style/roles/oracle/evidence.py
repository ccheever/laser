"""Validate the current base and preserve the original six-file sweep closure."""
import hashlib, json, os, runpy, shutil
from pathlib import Path

here=Path("roles/oracle")

def validate():
    root=Path("vendor/base/snapshot")
    upstream=Path("../../base/snapshot")
    shipped,=[d for d in root.iterdir() if d.is_dir() and d.name.isdigit()]
    newest=max((d for d in upstream.iterdir() if d.is_dir() and d.name.isdigit()),
               key=lambda d:int(d.name)) if upstream.is_dir() else None
    files={str(p.relative_to(shipped)):p for p in shipped.rglob("*") if p.is_file()}
    digests=json.loads(Path("oracle/base.json").read_text())
    assert files.keys()==digests.keys()
    label=(newest or shipped).name
    for name,p in sorted(files.items()):
        raw=p.read_bytes()
        assert hashlib.sha256(raw).hexdigest()==digests[name],name
        if newest: assert (newest/name).read_bytes()==raw,name
    print(len(files),"vendored files match base",label,flush=True)
    return dict(snapshot=label,files=digests)

def mutations(c, runner):
    # Rebuild precisely the original input graph. The additional modules
    # consume that graph, and no original file imports an additional module.
    root=Path.cwd()
    archive=c.work/"original"
    if archive.exists(): shutil.rmtree(archive)
    archive.mkdir()
    for p in root.iterdir():
        if p.name!="roles": (archive/p.name).symlink_to(p)
    manifest=Path("roles/SOURCES.txt").read_text().splitlines()
    old=json.loads((here/"sweep.json").read_text())["inputs"]
    original=[p for p in manifest if "roles/"+p in old]
    new=[p for p in manifest if p not in original]
    assert original+new==manifest
    shutil.copytree("roles",archive/"roles")
    (archive/"roles/SOURCES.txt").write_text("".join(p+"\n" for p in original))
    # Reconstruct only the identifier spelling from the original closure.
    # The hash assertion verifies every archived byte. The renamed session
    # code also has its own current sweep and is counted only there.
    for rel in ("session.lsrk", "oracle/refusal.lsrk", "oracle/extra/boundaries.lsrk"):
        unit=archive/"roles"/rel
        unit.write_text(unit.read_text().replace("ks_role_site_flags(", "ks_roles_unbound("))
    try:
        os.chdir(archive)
        sweep=runpy.run_path(str(here/"sweep.py"))
        stamp=sweep["identity"]()
        # The legacy driver predates --fast. Never run it implicitly.
        assert stamp==old, "refresh the changed original unit with a fast sweep"
        named=runpy.run_path(str(here/"faults.py"))
        c.stage["mutations"]=named["named"]()
        body=runpy.run_path(str(here/"run.py"))["code"]()
        data=runpy.run_path(str(here/"audit.py"))["audit"](c,body)
        data["superseded_session"]=data["counts"].pop("session.lsrk")
        data.update(compiler_pin=os.environ["LASER_PIN"],inputs=stamp)
        c.stage["sweep"]=data
    finally:
        os.chdir(root)
    extra=runpy.run_path(str(here/"residual.py"))["extra"]
    c.stage["unit_sweeps"]={name:extra(name) for name in ["session.lsrk",*new]}
