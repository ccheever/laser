"""Test every observed local binding independently in a fresh libtest process."""
import os
from pathlib import Path
import re
import subprocess

def challenge_returns(game, logs, exports):
    # Cargo reports the executable it actually used, including custom profile layouts.
    choices={}
    entries=set()
    for log in logs:
        binary=None
        for line in log.splitlines():
            m=re.search(r'Running .+ \((.+)\)$',line)
            if m:
                binary=game/m[1]
                assert binary.is_file(),binary
            for case,entry in re.findall(r'K_CALL\[([^\]]+)\]\[(\w+)\]',line):
                if entry in exports and binary:
                    choices.setdefault((binary,case),set()).add(entry)
                    entries.add(entry)
    assert entries
    refused={}
    for entry in sorted(entries):
        candidates=[pair for pair,fns in choices.items() if entry in fns]
        # Prefer a small CPU case to GPU initialization and large workloads.
        candidates.sort(key=lambda p: ('gpu' in p[1],len(choices[p]),p[1]))
        for binary,case in candidates:
            cmd=[binary,case,'--exact','--nocapture','--test-threads=1']
            r=subprocess.run(cmd,cwd=game,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                             env={**os.environ,'K_DROP_RETURN':entry})
            if (r.returncode and f'K_DROP[{entry}]' in r.stdout and '1 failed' in r.stdout
                    and 'OverflowTrap' in r.stdout):
                refused[entry]=case
                break
        else:
            raise AssertionError((entry,'no consumer rejected a missing return',r.stdout[-1200:]))
    return dict(entries=len(entries),refused=len(refused),cases=refused)
