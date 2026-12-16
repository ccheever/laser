"""Replay private and parent colour helpers under both tie settings in scratch."""
import csv, hashlib, os, shutil, subprocess, sys, tempfile
from pathlib import Path
from assembly import group, lower

def check():
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cl_diagnostics'
    work.mkdir(parents=True,exist_ok=True)
    name='diagnostics/vendor/color/common.lsrk'
    with (lower/'oracle/vendor-aliases.tsv').open() as f:
        row,=[r for r in csv.reader(f,delimiter='\t') if r[0]==name]
    for path,sha in (row[:2],row[2:]):
        assert hashlib.sha256((lower/path).read_bytes()).hexdigest()==sha
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        copy=Path(tmp)/group.name
        shutil.copytree(group,copy)
        platform=copy/'vendor/color/platform.lsrk'
        default=platform.read_text()
        assert 'COLOR_RIGHT_TIE: bool=false' in default
        for common in [row[0],row[2]]:
            shutil.copyfile(lower/common,copy/'vendor/color/common.lsrk')
            for tie in ('false','true'):
                platform.write_text(default.replace('COLOR_RIGHT_TIE: bool=false','COLOR_RIGHT_TIE: bool='+tie))
                subprocess.run([sys.executable,'-B','oracle/probe.py'],cwd=copy,
                    env=dict(os.environ,CD_LOWER=str(lower),CD_TRIAL='colour_check'),check=True)
                print(common,tie,'passed',flush=True)

if __name__=='__main__':check()
