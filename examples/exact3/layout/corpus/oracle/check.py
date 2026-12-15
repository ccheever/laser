"""Rebuild and replay the corpus port using only the supplied tools and trees."""
import csv
import hashlib
import json
import lzma
import os
from pathlib import Path
import platform
import re
import struct
import shutil
import subprocess
import sys

OUT = Path(os.environ['TMPDIR']).resolve()
LASER = os.environ['LASER']
RUST = Path(os.environ.get('RUST_TREE', '.')).resolve()
SRC = RUST / 'layout/corpus/src'
# Apple ld can read the SDK's arm64e.x1 stubs. The installed lld cannot.
if sys.platform == 'darwin':
    tools = OUT / 'bin'
    tools.mkdir(exist_ok=True)
    cc = tools / 'clang'
    cc.write_text(f"""#!{sys.executable}
import os, sys
cc={shutil.which('clang')!r}
os.execv(cc, [cc]+[a for a in sys.argv[1:] if a != '-fuse-ld=lld'])
""")
    cc.chmod(0o755)
    os.environ['PATH']=str(tools)+os.pathsep+os.environ['PATH']
COMMANDS = []
SOURCES = ['vendor/base/fields.lsrk','vendor/base/cursor.lsrk','vendor/base/number.lsrk','shared.lsrk','frames/geometry.lsrk','vendor/base/text.lsrk','vendor/base/radix.lsrk','vendor/base/pull.lsrk','frames/ranges.lsrk','frames/box_page.lsrk','frames/scroll_hosts.lsrk']


def run(*args, env=None, cwd=None, failure=False):
    args = list(map(str, args))
    label = ' '.join(args).replace(LASER, 'laser').replace(str(OUT), '$TMPDIR').replace(str(RUST), '$RUST_TREE')
    COMMANDS.append(label)
    print(label, flush=True)
    result = subprocess.run(args, env={**os.environ, **(env or {})}, cwd=cwd,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if bool(result.returncode) != failure:
        print(result.stdout.decode(errors='replace')[-3000:])
        raise RuntimeError(label)
    return result.stdout


def join(paths):
    return '\n'.join(re.sub('^from .*$', '', Path(p).read_text(), flags=re.M) for p in paths)


def layout():
    # Select the two existing layout/api functions and their exact declarations.
    shared=Path("vendor/layout/api/shared.lsrk").read_text()
    constants=re.findall(r"^const LA_(?:OVERFLOW|DISPLAY)_.*$",shared,re.M)
    pair=shared.split('record LaIndexPair:',1)[1].split('\n\n',1)[0]
    scroll=Path("vendor/layout/api/views/scroll.lsrk").read_text().split('record LaScrollStyle:',1)[0]
    return 'record LaIndexPair:'+pair+'\n'+'\n'.join(constants)+'\n'+scroll


def harvest():
    src = SRC/'geometry.rs'
    test = OUT/'fixture.rs'
    test.write_text(src.read_text().split('#[cfg(test)]\n', 1)[1])
    exe = OUT/'geometry'
    run('rustc', '--edition=2021', '--test', '-O', 'oracle/geometry.rs', '-o', exe,
        env={'LC_GEOMETRY': str(src), 'LC_FIXTURES': str(test)})
    vectors = OUT/'geometry.tsv'
    vectors.unlink(missing_ok=True)
    log = run(exe, '--test-threads=1', env={'LC_VECTORS': str(vectors)})
    assert b'0 failed' in log
    return vectors.read_bytes()


from vectors import raw, words, generate, stored


def replay(data):
    cases = []
    for line in dict.fromkeys(data.decode().splitlines()):
        a,b,m,unpublished,work,difference=line.split('\t')
        a,b,m=map(json.loads,(a,b,m))
        d=[0]*5
        if difference:
            node,edge,x,y=difference.split()
            edges='box pieces fragments lines scrollport x y width height piece-x piece-y piece-width piece-height line-x line-y line-width line-height port-x port-y port-width port-height scroll-width scroll-height'.split()
            d=[int(node),1+edges.index(edge),int(x!='-')+2*int(y!='-'),int(x) if x!='-' else 0,int(y) if y!='-' else 0]
        d.extend([int(unpublished),int(work),0])
        cases.append(f'pub fn test_lc_geo_{len(cases)}() -> bool:\n\tfacets fuel\n'
                     f'\treturn lc_check_frames(a: {words(a)}, b: {words(b)}, missing: {words(m)}, answer: {words(d)}, text: {raw(difference.encode())})\n')
    tests=join(['oracle/replay.lsrk'])+'\n'+'\n'.join(cases)
    return tests,tests.count('pub fn test_')


def test(source, count, bad=False):
    p=OUT/'replay.lsrk'
    p.write_text(source)
    result=json.loads(run(LASER, 'test', p, '--json', failure=bad))
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    assert result['passed']+result['failed']==count and bool(result['failed'])==bad
    return {k:result[k] for k in ['arms','passed','failed']}


def main():
    lib=layout()+join(SOURCES)
    path=OUT/'corpus.lsrk'
    path.write_text(lib)
    build=json.loads(run(LASER,'build',path,'--release','--lean','--static-lib',OUT/'libcorpus.a',
                         '--emit-abi',OUT,'--json'))
    assert build['ok']
    if 'build' in sys.argv: return
    if 'bench' in sys.argv:
        from bench import measure
        return measure(run,SRC,OUT)
    vec=Path('oracle/geometry.tsv.xz')
    if 'record' in sys.argv:
        vec.write_bytes(lzma.compress(harvest()))
    data=lzma.decompress(vec.read_bytes())
    checks,count=replay(data)
    checks+='\n'+generate('ranges')+'\n'+generate('pages')
    count=checks.count('pub fn test_')
    source=lib+'\n'+checks
    tests=test(source,count)
    if 'replay' in sys.argv: return
    assert harvest()==data
    from workspace import cases
    recorded=cases(run)
    for key,value in recorded.items(): assert value==stored(key), key
    old='want[p+14]==0'
    assert lib.count(old)==1
    mutation=test(source.replace(old,'want[p+14]!=0'),count,True)
    approved=build['lean_approved']
    total=build['lean_total']
    result={'exact3_pin':os.environ['EXACT3_PIN'],'compiler_pin':os.environ['K_PIN'],
            'host':platform.platform(),'rustc':run('rustc','--version').decode().strip(),
            'commands':COMMANDS, 'rung1':dict(approved=approved,total=total,residual=total-approved),
            'rung2':dict(tests=tests,mutant=mutation,records=len(data.splitlines()),
                         sha256=hashlib.sha256(data).hexdigest()),'rung3':'pending'}
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':
    main()
