"""Replay a file's frozen vector modes first, then the remaining tests."""
from pathlib import Path
import os, re, sys, json, hashlib
import run, fast
from focus import focus, decl

# The mode numbers come from examples.rs. Some entries depend on two
# owners, e.g. projections use both typeface and theme row admission.
MODES = {
    'relative': (0,1,2,6,7,19,27),
    'scale': (12,13,14,15,24,25),
    'theme': (16,17,18,23,28),
    'metrics': (3,4,5,6,7,8,22),
    'typeface': (10,11,20,21),
}

def extra(name=None):
    files=sorted((run.here/'cases').glob('*.lsrk')) if not name else [run.here/'cases'/(name+'.lsrk')]
    return ''.join('\n'+p.read_text() for p in files)

def selected(name):
    modes=MODES[name]
    replay=(run.here/'replay.lsrk').read_text()
    start=replay.index('\t\tif m<9: good=')
    end=replay.index('\t\tif not good:',start)
    branches=replay[start:end].splitlines()
    def action(m):
        for line in branches:
            condition,call=line.strip().split(': good=')
            if condition=='else' or condition.endswith('m=='+str(m)) or (m<9 and condition.endswith('m<9')) or (m<15 and condition.endswith('m<15')):
                return call
        raise AssertionError(m)
    code=''.join('\t\tif m=='+str(m)+': good='+action(m)+'\n' for m in modes)
    replay=replay[:start]+code+replay[end:]
    data=[bytes.fromhex(line.split()[1]) for line in (run.here/'vectors.txt').read_text().splitlines()]
    data=[b for b in data if int.from_bytes(b[:4],'little') in modes]
    assert set(modes)=={int.from_bytes(b[:4],'little') for b in data}
    raw=''.join('\\x%02x'%c for c in b''.join(data))
    check=extra(name)+'\n@export_abi\nfn test_ks_lengths_selected() -> bool:\n\tfacets fuel\n\treturn ks_replay_lengths(b"'+raw+'")\n'
    # Drop private checks unrelated to the selected file. The second
    # stage retains the entire replay and all the original boundary cases.
    key='\n// Owner sample.\n'
    body=focus(run.code()+'\n'+replay+key,key,check)
    return body+'\n'+check

def full():
    return fast.program()+'\n'+(run.here/'boundaries.lsrk').read_text()+extra()

def digest(text):
    return hashlib.sha256(text.encode()).hexdigest()

if __name__=='__main__':
    name=sys.argv[1]
    source=full() if name=='all' else selected(name)
    dest=Path(os.environ['KMUTATE_ROOT'])/('replay_'+name+'.lsrk')
    sys.exit(0 if fast.attempt(dest,source) else 1)
