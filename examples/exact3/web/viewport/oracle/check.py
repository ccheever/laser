import json, os, platform, random, re, shlex, shutil, statistics, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], failures=[])
stage = report['rung1'] = dict(commands=[])

def run(*args, reject=False, **kwargs):
    cmd = shlex.join(list(map(str,args))).replace(str(work),'$TMPDIR').replace(laser,'$LASER')
    stage['commands'].append(cmd)
    p = subprocess.run(args, capture_output=True, text=True, **kwargs)
    if bool(p.returncode) != reject:
        raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout

def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'

def fields():
    root = Path(env['RUST_TREE'])
    report.update(rust_pin=env['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    assert report['rustc'].split()[1] in (root/'rust-toolchain.toml').read_text()
    code = (root/'web/src/viewport_topology.rs').read_text()
    decl = work/'field.rs'
    decl.write_text(code[code.index('#[derive'):code.index('pub(super) struct Watches')])
    names = work/'names'
    inputs = re.findall(r'Self::\w+ => "(\w+)"',decl.read_text())[:6]
    for test in ['viewport','viewport_copies']:
        inputs.extend(re.findall(r'"(\w+)"',(root/f'web/tests/{test}.rs').read_text()))
    names.write_text('\n'.join(dict.fromkeys(inputs)))
    binary=work/'fields'
    flags=['--cfg','bench','-L',work,'-lstatic=viewport'] if mode=='bench' else []
    run('rustc','--edition=2021','-O','oracle/fields.rs',*flags,'-o',binary,
        env=dict(env,FIELD_SOURCE=str(decl),FIELD_NAMES=str(names),ABI=str(work/'viewport.rs')))
    if mode=='bench':
        pairs=[list(map(int,row.split())) for row in run(binary,'bench').splitlines()]
        rng=random.Random(1879)
        def summary(a):
            boot=sorted(statistics.median(rng.choices(a,k=len(a))) for _ in range(4000))
            return [statistics.median(a),boot[100],boot[-101]]
        data=dict(columns='calls input_bytes rust_ns k_ns control_ns',raw=pairs,
                  delta_ns=summary([(k-r)/n for n,_,r,k,c in pairs]),
                  noise_ns=summary([(c-r)/n for n,_,r,k,c in pairs]))
        print(json.dumps(data))
        Path('baseline.json').write_text(json.dumps(data,indent=2)+'\n')
        return
    output=run(binary)
    if mode=='harvest': Path('oracle/fields.tsv').write_text(output)
    assert output==Path('oracle/fields.tsv').read_text()

def field_tests():
    lines=['pub fn test_web_viewport_fields() -> bool:','\tfacets fuel']
    for row in Path('oracle/fields.tsv').read_text().splitlines():
        data,tag=row.split('\t')
        lines.append(f'\tif web_viewport_field({literal(bytes.fromhex(data))})!={tag}: return false')
    stage['names']=len(lines)-2
    return '\n'.join(lines+['\treturn true\n'])

def main():
    global stage
    if mode=='harvest': return fields()
    for path in Path('vendor/base').glob('*.lsrk'):
        snap=sorted(Path('../../base/snapshot').glob('[0-9]*'))[-1]
        assert path.read_bytes()==(snap/path.name).read_bytes()
        print(path.name,snap.name)
        shutil.copy(path,work)
    for path in list(Path('vendor/contract').glob('*.lsrk'))+[Path('../sanitize/sanitize.lsrk'),Path('../types.lsrk')]:
        shutil.copy(path,work)
    src=work/'viewport.lsrk'
    body='\n'.join(p.read_text() for p in [Path('common.lsrk')]+sorted(set(Path('.').glob('*.lsrk'))-{Path('common.lsrk')}))
    src.write_text(body)
    for target in ['native64','wasm32']:
        r=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
        assert r['ok'] and r['lean_certify_ok']
        n=r['lean_approved_sites']
        stage[target]=dict(approved=n,residual=r['lean_total_sites']-n)
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libviewport.a')
    run(laser,'build',src,'--release','--lean','--target=wasm32','-o',work/'viewport.wasm')
    stage=report['rung2']=dict(commands=[])
    if mode!='k': fields()
    if mode=='bench': return
    test=work/'replay.lsrk'
    from replay import cases
    rows=[json.loads(x) for x in Path('oracle/vectors.jsonl').read_text().splitlines()]
    stage['vectors']=len(rows)
    test.write_text(body+'\n'+field_tests()+cases(rows,literal))
    r=json.loads(run(laser,'test',test,'--pilot-fuel','200000000','--json'))
    print(r,flush=True)
    assert r['ok'] and r['arms']==['native-o3','native-asan-ubsan','pilot']
    stage.update(passed=r['passed'],arms=r['arms'])
    test.write_text(test.read_text().replace('b"verticalViewportSegments"): return 5','b"verticalViewportSegments"): return 4',1))
    assert json.loads(run(laser,'test',test,'--pilot-fuel','200000000','--json',reject=True))['failed']
    stage['refused']=['vertical field tag']

try:
    main()
except Exception as e:
    report['failures'].append(str(e))
    raise
finally:
    if mode=='check': Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
