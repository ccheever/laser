"""Link the published owners once, in the native owner entry."""
import json
import os
from pathlib import Path
import shutil
import subprocess


def files():
    return [Path("types.lsrk"), *(Path("shared", n+".lsrk") for n in
                                 ('surface_js_context','surface_listener','root_frame','wake_callback','property_request','surface_bytes','captured_logs','text'))]


def stage(tmp):
    tmp.mkdir(exist_ok=True, parents=True)
    shutil.copyfile("types.lsrk", tmp / "types.lsrk")
    shared = []
    for src in files()[1:]:
        shutil.copyfile(src, tmp / src.name)
        shared.append(src.read_text())
    source = Path("surface/storage/registry.lsrk").read_text()
    # --owner accepts only declarations in siblings. Join executable
    # siblings exactly once, preserving the import of TuiRequest.
    prefix = 'from "types.lsrk" import TuiRequest\n' + "\n".join(
        line for part in shared for line in part.splitlines() if not line.startswith("from "))+"\n"
    body = "\n".join(s for s in source.splitlines() if not s.startswith("from "))+"\n"
    entry = tmp / "registry.lsrk"
    entry.write_text(prefix+body)
    return entry


def build(tmp):
    entry = stage(tmp / "registry")
    cmd = [os.environ["LASER"], "build", entry, "--owner", "TuiRegistry",
           "--release", "--lean", "--emit-abi", tmp, "--static-lib", tmp/"libregistry.a", "--json"]
    p = subprocess.run(cmd, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(p.stdout[-2000:] + p.stderr[-2000:])
    result = json.loads(p.stdout)
    assert result["owner"] == "TuiRegistry" and result["verification_mode"] == "lean4"
    from runpy import run_path
    run_path("surface/oracle/link.py")["localize"](tmp/"libregistry.a",owner=True)
    return result
