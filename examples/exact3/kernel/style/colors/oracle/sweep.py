"""Run K tests in kmutate's copy with the lead's immutable providers."""
from pathlib import Path
import os, sys, subprocess, json
import run as replay
root=Path(os.environ["KS_STYLE_DIR"])
sys.path.insert(0,str(root/"oracle"))
from focus import focus
from test_report import complete
replay.root=root
unit=sys.argv[1]
tests={"profiles":"profile","holders":"holder","registry":"registry","marks":"visit"}.get(unit)
fixture=Path("oracle/"+tests+"_tests.lsrk").read_text() if tests else replay.tests(True)
if unit=="registry": fixture+=Path("oracle/pressure.lsrk").read_text()
if unit=="marks":
    # Every reference StyleId, including codecs that hold no colors.
    rows=[bytes.fromhex(line.split()[1]) for line in Path("oracle/vectors.txt").read_text().splitlines()]
    cases=[row for row in rows if row[0]==6]
    assert cases
    fixture+="\n@export_abi\nfn test_ks_visit_codecs() -> bool:\n"
    for row in cases:
        codec=int.from_bytes(row[16:24],"little")
        fixture+=f"\tif ks_style_coloured({codec})!={str(bool(row[4])).lower()}: return false\n"
    fixture+="\treturn true\n"
original=root/"colors"/(unit+".lsrk")
body=replay.code()
text=original.read_text()
assert body.count(text)==1
if tests:
    body=focus(body,text,fixture)
path=Path(os.environ["KMUTATE_ROOT"])/"trial.lsrk"
path.write_text(body.replace(text,Path(unit+".lsrk").read_text())+"\n"+fixture)
r=subprocess.run([os.environ["LASER"],"test",path,"--json"],text=True,capture_output=True)
if r.returncode:
    print(r.stdout[:1500],r.stderr[:1000])
    sys.exit(1)
complete(json.loads(r.stdout),[path])
