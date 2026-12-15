"""Build the pinned oracle and replay raw u32 words. All products stay in scratch."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

root = Path.cwd()
oracle = root / 'oracle/schedule'
work = Path(sys.argv[1])
lane = Path(os.environ['LANE_ROOT'])
game = lane / 'rust/game'
target = Path(os.environ['CARGO_TARGET_DIR'])
laser = os.environ['LASER']
pins = Path(os.environ['KPORT'])
evidence = dict(exact3=(pins/'exact3-pin').read_text().strip(),
                compiler=(pins/'compiler-pin').read_text().strip(),
                host=platform.platform(), commands=[], rungs={})
def run(*cmd, cwd=work, fail=False, label=None):
    argv = list(map(str,cmd))
    p = subprocess.run(argv, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    log = label or f'log{len(evidence["commands"])}'
    (work/log).write_text(p.stdout)
    short = ' '.join(argv).replace(str(work),'$work').replace(str(lane),'$LANE_ROOT').replace(laser,'$LASER')
    evidence['commands'].append(dict(command=short,exit=p.returncode))
    if bool(p.returncode) != fail:
        sys.exit(short+'\n'+p.stdout[-2500:])
    return p.stdout

def harvest():
    global libs
    report = run('cargo','build','--message-format=json','--offline','--locked','--release','-p','exact-game-render-core',cwd=game)
    libs = {str(Path(f).parent) for row in report.splitlines() if row.startswith('{')
            for f in json.loads(row).get('filenames',[])}
    test = (game/'render-core/tests/suite.rs').read_text()
    expr = test.split('fn scheduled_pass_builder_example() {')[1].split('let pass = ')[1].split(';')[0]
    (work/'suite_example.rs').write_text('fn suite_example() -> ScheduledPass { '+expr+' }\n')
    shutil.copy(oracle/'reference.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *['-Ldependency='+p for p in sorted(libs)],'--extern',
        'exact_game_render_core='+str(target/'release/libexact_game_render_core.rlib'),
        work/'reference.rs','-o',work/'reference',cwd=game)
    return run('./reference')

def bench():
    import random
    import statistics as stats
    run(laser,'build','rc.lsrk','--release','--lean','--emit-abi','abi','--static-lib','librc.a')
    shutil.copy(oracle/'bench.rs',work)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes','-C','codegen-units=1',
        *['-Ldependency='+p for p in sorted(libs)],'--extern',
        'exact_game_render_core='+str(target/'release/libexact_game_render_core.rlib'),
        work/'bench.rs','-Lnative='+str(work),'-lstatic=rc','-o',work/'bench',cwd=game)
    results = run('./bench',label='paired.csv')
    print(results)
    rows = [list(map(int,r.split(','))) for r in results.splitlines()[2:]]
    rng = random.Random(401)
    for a,b in [(4,2),(4,3),(5,2)]:
        change = [100*(r[a]/r[b]-1) for r in rows]
        boot = sorted(stats.median(rng.choices(change,k=len(rows))) for _ in range(10000))
        print(a,b,'paired median %',stats.median(change),'95% CI',boot[250],boot[9750])

def check():
    schema = (root/'types.lsrk').read_text()
    shutil.copy(root/'types.lsrk',work)
    src = schema
    for path in ['builders.lsrk']:
        shutil.copy(root/'schedule'/path,work)
        run(laser,'build',path,'--lean','--release','--emit-abi',path+'.abi','--static-lib',path+'.a')
        src += '\n'+re.sub('^from .*','',(work/path).read_text(),flags=re.M)
    (work/'rc.lsrk').write_text(src)
    data = harvest()
    assert data == (oracle/'defaults.txt').read_text(), 'Rust vectors changed'
    if sys.argv[2]=='bench': return bench()
    fields = schema.split('pub record RcScheduledPass:\n')[1].split('\n\n')[0].splitlines()
    checks = ['fn rc_matches(p: RcScheduledPass, expected: Slice[u8]) -> bool:', '\tfacets no_gc']
    for i,line in enumerate(fields):
        name, ty = line.strip().split(': ')
        value = 'p.'+name if ty=='u32' else 'as_u32(p.'+name+')'
        checks.append(f'\tif {value}!=expected.read_u32_le({4*i}): return false')
    checks.append('\treturn true\n')
    raw = b''.join(int(v).to_bytes(4,'little') for v in data.split())
    literal = ''.join('\\x%02x'%x for x in raw)
    tests = src+'\n'+'\n'.join(checks)+(oracle/'replay.lsrk').read_text()
    tests += f'\npub fn test_rc_defaults() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_replay_default(b"{literal}")\n'
    (work/'tests.lsrk').write_text(tests)
    lean = json.loads(run(laser,'verify','rc.lsrk','--lean','--json'))
    assert lean['ok'] and lean['lean_certify_ok']
    evidence['rungs'][1] = {k:lean[k] for k in ('verified_fns','lean_total_sites','lean_approved_sites')}
    print(run(laser,'test','tests.lsrk'))
    run(laser,'build','rc.lsrk','--release','--lean','--target=wasm32','-o','rc.wasm')
    run(laser,'build','tests.lsrk','--release','--lean','--target=wasm32','-o','tests.wasm')
    evidence['wasm_tests'] = int(run('node',oracle/'wasm.js'))
    edits = [('color','alpha: 1065353216','alpha: 0'),('depth','p.name=2','p.name=1'),
             ('clear','p.clear_depth=depth','p.clear_depth=present'),('reads','p.reads=first','p.reads=count')]
    for name,old,new in edits:
        assert src.count(old)==1
        (work/'mutant.lsrk').write_text(tests.replace(old,new,1))
        assert 'FAIL test_rc_' in run(laser,'test','mutant.lsrk',fail=True,label=name), name
    evidence['rungs'][2] = dict(cases=len(data.splitlines()),arms=3,mutations=len(edits))
    evidence['rungs'][3] = dict(files=0)
    (root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(evidence['rungs'])

if __name__ == '__main__':
    check()
