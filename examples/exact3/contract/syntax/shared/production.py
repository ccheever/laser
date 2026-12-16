"""Extract a K module from a production join, retaining declaration order."""
from pathlib import Path
import re
import subprocess
import sys
import tempfile

shared = Path(__file__).resolve().parent
src = shared.parent


def syntax(out, groups):
    out.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=out) as work:
        subprocess.run([sys.executable, "-B", src/"oracle/join.py", work, *groups], check=True)
        return (Path(work)/"joined.lsrk").read_text() + (src/"cursor/assembly.lsrk").read_text()


def module(path, body, public):
    # Exports are for K callers only. No host ABI for parser internals.
    body = re.sub(r'^@export_abi\n|^pub ', '', body, flags=re.M)
    parts = re.split(r'(?=^(?:record|sum|fn|const) \w+)', body, flags=re.M)
    decls = {}
    for part in parts[1:]:
        name = part.split()[1].split('(')[0].split(':')[0]
        assert name not in decls, name
        decls[name] = part
    needed = set(public)
    missing = needed - decls.keys()
    if missing:
        raise ValueError(f"{path.name} missing {sorted(missing)}")
    todo = list(needed)
    while todo:
        code = re.sub(r'b"(?:[^"\\]|\\.)*"|//[^\n]*', '', decls[todo.pop()])
        words = set(re.findall(r'\b\w+\b', code))
        more = (words & decls.keys()) - needed
        todo.extend(more)
        needed.update(more)
    path.write_text(''.join(('pub ' if name in public else '') + part
                            for name, part in decls.items() if name in needed))
