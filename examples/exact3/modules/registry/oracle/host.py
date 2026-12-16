"""Run both binaries on private trees and compare status, output and file contents."""
from pathlib import Path
import os, shutil, subprocess, hashlib, re

def exports(crate,exe):
    path=crate/'declarations'
    original=crate/'reference-declarations'
    path.rename(original)
    results={}
    def case(label,code):
        p=subprocess.run([exe],capture_output=True,timeout=120)
        assert p.returncode==code and not p.stdout,(label,p.stderr)
        stderr=p.stderr.replace(os.fsencode(path),b'<dir>').decode()
        if path.is_symlink() or not path.is_dir():
            tree=None
        else:
            tree={f.name:('link' if f.is_symlink() else 'dir' if f.is_dir() else
                        hashlib.sha256(f.read_bytes()).hexdigest()) for f in path.iterdir()}
        results[label]=[code,stderr,tree]
    try:
        case('missing',1)
        path.symlink_to(original,target_is_directory=True)
        case('symlink',1)
        path.unlink()
        path.mkdir()
        (path/'app.json').write_bytes(b'preserve')
        case('unknown',1)
        (path/'app.json').unlink()
        leaf=path/'clipboard.json'
        leaf.symlink_to(original/leaf.name)
        case('linked leaf',1)
        leaf.unlink()
        leaf.mkdir()
        case('wrong type',1)
        leaf.rmdir()
        case('create',0)
        leaf.write_bytes(b'old')
        case('replace',0)
        assert {f.name:f.read_bytes() for f in path.iterdir()}=={f.name:f.read_bytes() for f in original.iterdir()}
        return results
    finally:
        if path.is_symlink():path.unlink()
        if path.exists():shutil.rmtree(path)
        original.rename(path)

def counts(output):
    groups=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',output)
    assert groups and 'FAILED' not in output
    return dict(zip(('passed','failed','ignored'),map(sum,zip(*[tuple(map(int,row)) for row in groups]))))

def hits(folder,expected):
    found={p.name for p in folder.iterdir() if p.read_bytes()==b'1'}
    def require(names):
        if expected-names: raise ValueError(sorted(expected-names))
    require(found)
    for key in expected:
        try:require(found-{key})
        except ValueError: continue
        raise AssertionError('bypass accepted: '+key)
    return sorted(found)
