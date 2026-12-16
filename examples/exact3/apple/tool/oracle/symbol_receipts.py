"""Use a pin-specific symbols rerun only for the exact reviewed source tree."""
from hashlib import sha256
import json
import os
from pathlib import Path
import sys

import compiler_guard

receipts=("mutations.json","integration.json")
here=Path(__file__).resolve().parent


def sources(root):
    files=[root/"types.lsrk"]
    for file in sorted((root/"symbols").rglob("*")):
        if not file.is_file() or "__pycache__" in file.parts:continue
        if file.parent==root/"symbols" and file.name in (*receipts,"evidence.json"):continue
        files.append(file)
    return {str(file.relative_to(root)):sha256(file.read_bytes()).hexdigest() for file in files}


def identity(root,toolchain):
    symbols=root/"symbols"
    source="\n".join((symbols/name).read_text() for name in (symbols/"order").read_text().splitlines())
    return dict(compiler_pin=toolchain["compiler_pin"],exact3_pin=os.environ["EXACT3_PIN"],
                k_sha256=sha256(source.encode()).hexdigest())


def file_for(pin):
    return here/("symbols-"+pin["compiler_pin"][:12]+".json")


def capture(root,scratch):
    pin=json.loads((scratch/"pin.json").read_text())
    compiler_guard.verify(pin)
    before=sources(root)
    staged=sources(scratch)
    integration="symbols/oracle/integrate.py"
    original=(root/integration).read_text()
    serial=original.replace('"cargo","test","--offline"','"cargo","test","--jobs","1","--offline"')
    assert original!=serial and (scratch/integration).read_text()==serial
    assert dict(staged,**{integration:before[integration]})==before
    expected=identity(root,pin)
    rows={name:json.loads((scratch/"symbols"/name).read_text()) for name in receipts}
    assert all(r["identity"]==expected for r in rows.values())
    assert rows["integration.json"]["claimed"] is False
    record=dict(toolchain=pin,sources=before,serial_driver=staged[integration],receipts=rows)
    compiler_guard.verify(pin)
    file_for(pin).write_text(json.dumps(record,indent=2)+"\n")


def stage(clone):
    pin=compiler_guard.identity()
    path=file_for(pin)
    if not path.exists():return None
    record=json.loads(path.read_text())
    if record["toolchain"]!=pin or record["sources"]!=sources(clone):return None
    expected=identity(clone,pin)
    changed=[]
    for name in receipts:
        file=clone/"symbols"/name
        fresh=record["receipts"][name]
        if fresh["identity"]!=expected:raise ValueError("incorrect receipt "+name)
        if file.is_file() and json.loads(file.read_text())["identity"]==expected:continue
        file.write_text(json.dumps(fresh,indent=2)+"\n")
        changed.append(name)
    if not changed:return None
    print("Using",path.name,"for",changed,flush=True)
    return dict(path="oracle/"+path.name,sha256=sha256(path.read_bytes()).hexdigest(),files=changed)


if __name__=="__main__":
    capture(here.parent,Path(sys.argv[1]).resolve())
