"""Reproduce the Tools receipt in the caller's Cargo target directory."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

home = Path(__file__).resolve().parents[1]
core = Path(os.environ.get('TOOLS_CORE', home.parent))
oracle = home/'oracle'
laser = os.environ['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []
target = Path(os.environ['CARGO_TARGET_DIR'])


def run(*args, cwd=None):
    cmd = ' '.join(map(str, args)).replace(laser, 'laser').replace(str(home), '$TOOLS')
    cmd = re.sub(r'(-Ldependency=\S+ )+', '[Cargo dependency paths] ', cmd)
    commands.append(cmd.replace(str(target), '$CARGO_TARGET_DIR'))
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, cwd=cwd)
    if p.returncode:
        print(cmd, p.stdout[-3000:], file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout


def library():
    files = [core/f for name in ['base/join','base/data.join'] for f in (core/name).read_text().splitlines()]
    files += [core/'saves'/p for p in ['head.lsrk','parse.lsrk','plan.lsrk']]
    return '\n'.join(f.read_text() for f in files).replace('@export_abi\n','') + '\n' + '\n'.join(
        (home/f).read_text() for f in (home/'join').read_text().splitlines())


def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in s.encode())+'"'


def tests():
    src = [library(), (oracle/'cases.lsrk').read_text()]
    for i, line in enumerate((oracle/'stock.tsv').read_text().splitlines()):
        kind,*args = line.split('\t')
        from vectors import case
        src.append(f'pub fn test_gc_tools_{kind}_{i}() -> bool:')
        src.extend('\t'+stmt for stmt in case(kind,args,lit))
    return '\n'.join(src)+'\n'


def replay(mutant=False):
    src = tests()
    if mutant:
        from filter import select
        src=select(src,os.environ['SUBJECT'])
    count = src.count('pub fn test_gc_tools_')
    assert count>0
    if not mutant:
        Path('tests.lsrk').write_text(src)
        log = run(laser,'test','tests.lsrk','--json')
        Path('tests.json').write_text(log)
        report = json.loads(log)
        assert report['ok'] and report['passed']==count and report['test_report_version']==2
        entry, = report['entries']
        assert entry['status']=='complete' and entry['path']=='tests.lsrk'
        assert len(entry['tests'])==count and all(x['status']=='passed' for x in entry['tests'])
        print(count,'three-arm cases passed',flush=True)
    Path('wasm.lsrk').write_text(src.replace('pub fn test_gc_tools_', '@export_abi\npub fn test_gc_tools_'))
    run(laser,'build','wasm.lsrk','--target=wasm32','--dev' if mutant else '--release','--lean','-o','tests.wasm')
    print(run('node',oracle/'wasm.mjs',str(count)),flush=True)
    return count


if __name__=='__main__':
    assert mode=='mutation'
    replay(True)
