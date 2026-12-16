"""Reuse only identical successful fault runs within this scratch directory."""
from pathlib import Path
import hashlib
import json
from run import commands, compiler_pin, scratch, test

def checked(source,name,failure=False):
    if not failure:
        return test(source,name)
    parent=Path(__file__).resolve().parents[2]/"oracle"
    key = hashlib.sha256((compiler_pin()+name+source).encode())
    for file in ("run.py","test_report.py","section.py"):
        key.update((parent/file).read_bytes())
    dest=scratch/("test-"+key.hexdigest()+".json")
    if dest.exists():
        saved=json.loads(dest.read_bytes())
        assert saved["failed"]>0
        commands.extend(saved["commands"])
        print(name,"previously refused",saved["failed"],flush=True)
        return saved["failed"]
    start=len(commands)
    count=test(source,name,True)
    assert count>0
    dest.write_text(json.dumps(dict(commands=commands[start:],failed=count)))
    return count
