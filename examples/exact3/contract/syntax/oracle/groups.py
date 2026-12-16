"""Isolate writers and use only evidence produced during this check."""
import hashlib
import json
from pathlib import Path
import shutil

def stage():
    root=Path(__file__).resolve().parents[1]
    # Some checks publish next to the group sources. Never run those
    # writers in the checkout, and never inherit a past evidence file.
    def ignore(base,names):
        return [name for name in names if name in ("evidence.json","__pycache__") or
                Path.cwd().is_relative_to((Path(base)/name).resolve())]
    # Groups refer to ../../base from the crate root. Keep the checkout
    # layout even when running from a fresh disposable copy.
    shutil.copytree(root,Path("workspace/contract/syntax"),ignore=ignore)
    # The inline probe builds a smaller module than its production graph.
    # Include the same shared constructor in that scratch-only link.
    probe=Path("workspace/contract/syntax/inline/oracle/join.sh")
    if probe.is_file() and "shared/inline_rows.lsrk" in json.loads(Path("joined.json").read_text()):
        anchor='"$src/normalize/objects.lsrk"'
        code=probe.read_text()
        assert code.count(anchor)==1
        probe.write_text(code.replace(anchor,anchor+' "$src/shared/inline_rows.lsrk"'))
    Path("workspace/base").symlink_to(root.parents[1]/"base",target_is_directory=True)

def result(group):
    assert Path(group+".status").read_text().strip()=="0"
    log=Path(group+".log").read_text()
    report={"command":f"cd {group} && ./check.sh","exit":0}
    # The grammar groups also write their reports under the freshly allocated
    # target directory. Other owners write into the staged source tree.
    staged=Path("workspace/contract/syntax",group)
    evidence=staged/"evidence.json"
    if group in ("tree","members","walk","expr","decl","view","steps","normalize",
                 "substitute","inline","format","migrate"):
        work=Path(log.splitlines()[0]).resolve()
        target=Path.cwd().parent/"groups"/group
        assert work.is_relative_to(target.resolve()),work
        evidence=work/"evidence.json"
    if not evidence.exists() and not (staged/"oracle/evidence.py").exists():
        return report
    raw=evidence.read_bytes()
    detail=json.loads(raw)
    for pin in ("compiler","exact3"):
        expected=Path(pin+"-pin").read_text().strip()
        key="rust" if group=="migrate" and pin=="exact3" else pin
        assert detail.get(pin+"_pin",detail.get(key))==expected,(group,pin)
    report["sha256"]=hashlib.sha256(raw).hexdigest()
    report["detail"]=detail
    return report

if __name__=="__main__":
    stage()
