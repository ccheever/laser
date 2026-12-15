"""Use the same vector bodies as the full replay for a single edited source."""
import json
from pathlib import Path
import os
import re
import shutil
import subprocess
import sys
import tempfile

from check import env, work, root, vectors


def focused(unit):
    if unit=="stream.lsrk":
        from lifecycle_tests import stream
        from projections import selected
        return replay(list(stream()),[selected(Path("../vendor/base/text.lsrk").read_text(),
                                                "base_scalar base_validate"),Path(unit).read_text()])
    if unit in ("lifecycle.lsrk","message.lsrk"):
        from lifecycle_tests import policy, messages
        from projections import selected
        if unit=="message.lsrk":
            checks=list(messages())
            pieces=[Path("arguments.lsrk").read_text(),Path(unit).read_text()]
        else:
            checks=list(policy())
            parts=[Path("../shared/"+name+".lsrk").read_text() for name in ["publication","restore"]]
            parts+=[selected(Path("../shared/building.lsrk").read_text(),"at_building_new at_building_release"),Path(unit).read_text()]
            text=re.sub(r'^from "types\.lsrk" import .*$',"", "\n".join(parts), flags=re.M)
            pieces=['from "types.lsrk" import AtStore, AtCataloguePublication, AtBuilding',text]
        return replay(checks,pieces)
    if unit == "machine.lsrk":
        import machine_tests as tests
        kind = "root"
        inputs = ["../shared/store_rows.lsrk", "arguments.lsrk", unit]
    elif unit == "store_io.lsrk":
        import io_tests as tests
        kind = "io"
        inputs = ["../shared/lock.lsrk",unit]
    else:
        raise ValueError(unit)
    rows = [json.loads(row) for row in vectors.read_bytes().splitlines()]
    checks = [tests.case(i,r) for i,r in enumerate(rows) if r.get("store")==kind]
    assert checks
    checks.extend(tests.boundaries())
    pieces = [Path(x).read_text() for x in inputs]
    return replay(checks,pieces)


def replay(checks,pieces):
    text = "\n".join(pieces + checks)
    line = 'from "types.lsrk" import AtStore\n'
    if line in text:
        text = line + text.replace(line, "")
    with tempfile.TemporaryDirectory(dir=work) as directory:
        folder = Path(directory)
        shutil.copyfile(root/"types.lsrk",folder/"types.lsrk")
        (folder/"focused.lsrk").write_text(text)
        p = subprocess.run([env["LASER"],"test","focused.lsrk"],cwd=folder,env=env,
                           capture_output=True,text=True)
        log = p.stdout + p.stderr
        if p.returncode or f"{len(checks)}/{len(checks)} passed" not in log or "3-arm parity" not in log:
            raise SystemExit(log[:600])
        print(log[:195])


if __name__ == "__main__":
    focused(sys.argv[1])
