"""Target format and enum choices outside the scalar mutation sample."""
from pathlib import Path
import os
import subprocess

def check(source,tests,work,native):
    changes={
        'syntax': ('b"expected value"', 'b"invalid input"'),
        'position': ('b" column "', 'b" offset "'),
        'required': ('b"missing field `"', 'b"missing key `"'),
        'variant': ('b"unknown variant `"', 'b"unexpected case `"'),
        'class': ('b"\\"usage\\""', 'b"\\"environment\\""'),
        'action': ('b"kind files "', 'b"kind argv "'),
        'record': ('b"path revision bytes "', 'b"revision path bytes "'),
        'escape': ('let n=base_quote(s: text,', 'let n=base_quote(s: text.take(0),'),
    }
    hits={}
    for name,(before,after) in changes.items():
        pos=source.rindex(before)
        mutant=source[:pos]+source[pos:].replace(before,after,1)
        (work/"codec_bad.lsrk").write_text(mutant+"\n"+tests)
        p=subprocess.run([os.environ["LASER"],"test","codec_bad.lsrk"],cwd=work,env=native,
                         text=True,capture_output=True)
        log=p.stdout+p.stderr
        (work/f"codec-{name}.log").write_text(log)
        hits[name]=log.count("FAIL test_at_")
        if not p.returncode or not hits[name]:
            raise RuntimeError(f"no named assertion failed for {name}: {log[-700:]}")
        print(name,hits[name],"failed assertions",flush=True)
    return hits
