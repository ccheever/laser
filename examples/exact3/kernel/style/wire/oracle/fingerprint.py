"""Identify the compiled replay and its sources for repeat mutation runs."""
from pathlib import Path
from hashlib import sha256
import os, shutil, subprocess

here = Path(__file__).resolve().parent

def inputs(body, fixture):
    def digest(data):
        return sha256(data).hexdigest()
    paths = [here/name for name in ("run.py","replay.lsrk","provider.py","sweep.py",
                                     "fingerprint.py","mutations.tsv","vectors.txt")]
    paths += [here.parents[1]/"oracle"/name for name in ("focus.py","writers.py","test_report.py")]
    paths += [here.parent/name for name in (here.parent/"SOURCES.txt").read_text().splitlines()]
    return dict(compiler=subprocess.check_output(["git","rev-parse",os.environ["K_PIN"]+"^{commit}"],text=True).strip(),
                joined_k=digest(body.encode()), replay=digest(fixture.encode()),
                files={str(p.relative_to(here.parents[1])): digest(p.read_bytes()) for p in paths})
