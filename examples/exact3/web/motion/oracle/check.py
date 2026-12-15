import json, os, platform, shlex, struct, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
rust = Path(env['RUST_TREE'])
laser = env['LASER']
evidence = dict(rust_pin=env.get('EXACT3_PIN','fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f'),
                compiler_pin=env.get('K_PIN','dc92ac9bdf9c69cb80b57c2959c232341494323a'),
                host=platform.platform(), failures=[])
stage = evidence['rung1'] = {'commands': []}

def run(*args, reject=False, **kw):
    cmd=shlex.join(list(map(str,args))).replace(laser,'$LASER').replace(str(work),'$TMPDIR').replace(str(rust),'$RUST_TREE').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    stage['commands'].append(cmd)
    p=subprocess.run(args, text=True, capture_output=True, **kw)
    if bool(p.returncode)!=reject:
        raise RuntimeError(cmd+'\n'+p.stdout[-3000:]+p.stderr[-3000:])
    return p.stdout

def cargo(action,*args):
    return run('cargo',action,'--locked','--offline','--manifest-path',rust/'Cargo.toml','-p','exact-web-motion',*args)

def verify(src,target):
    v=json.loads(run(laser,'verify',src,'--lean','--target='+target,'--json'))
    assert v['ok'] and v['lean_certify_ok'] and v['verification_mode']=='lean4',v
    a=v['lean_approved_sites']
    stage[target]=dict(approved=a,residual=v['lean_total_sites']-a,functions=v['total_fns'])

def stock():
    log=cargo('build','--release','--message-format=json')
    libs=['-L',env['CARGO_TARGET_DIR']+'/release/deps']
    for row in map(json.loads,log.splitlines()):
        for name in row.get('filenames',[]):
            if name.endswith('.rlib'): libs.extend(['-L',str(Path(name).parent)])
        if row.get('target',{}).get('name') in ['exact_motion','exact_web_motion']:
            for name in row['filenames']:
                if name.endswith('.rlib'):
                    libs.extend(['--extern',row['target']['name']+'='+name,'-L',str(Path(name).parent)])
    return libs

def literal(name,rows):
    data=b"".join(struct.pack("<Q",int(x,16)) for x in rows.split())
    return f'const {name}: Slice[u8]=b"'+"".join(chr(92)+"x%02x"%b for b in data)+chr(34)+chr(10)

def replay(body):
    global stage
    stage=evidence['rung2']={'commands':[]}
    libs=stock()
    run('rustc','-Cpanic=abort','--edition=2021','oracle/node.rs',*libs,'-o',work/'node')
    rows=run(work/'node')
    assert rows==Path('oracle/node.txt').read_text()
    stage['node_vectors']=len(rows.splitlines())
    data=b''.join(struct.pack('<Q',int(x,16)) for x in rows.split())
    tests='const WM_NODE: Slice[u8]=b"'+''.join('\\x%02x'%b for b in data)+'"\n'+Path('oracle/node.lsrk').read_text()
    run('rustc','-Cpanic=abort','--edition=2021','oracle/codec.rs',*libs,'-o',work/'codec')
    rows=run(work/'codec')
    assert rows==Path('oracle/codec.txt').read_text()
    stage['codec_vectors']=len(rows.splitlines())
    tests+=literal('WM_CODEC',rows)+Path('oracle/codec.lsrk').read_text()
    stage['refused']=[]
    mutations=[line.split('\t') for line in Path('oracle/mutations.tsv').read_text().splitlines()]
    for mutation,before,after in [('', '', ''),*mutations]:
        src=work/('mutant.lsrk' if mutation else 'test.lsrk')
        if mutation: assert body.count(before)==1,mutation
        src.write_text(body.replace(before,after)+tests)
        v=json.loads(run(laser,'test',src,'--json',reject=bool(mutation)))
        assert v['arms']==['native-o3','native-asan-ubsan','pilot']
        if mutation:
            assert v['failed']>0
            stage['refused'].append(mutation)
        else:
            assert v['passed'] and v['ok']
            stage.update(passed=v['passed'],arms=v['arms'])

def main():
    src=work/'webmotion.lsrk'
    body=Path('codec.lsrk').read_text()
    src.write_text(body)
    verify(src,'native64')
    run(laser,'build',src,'--release','--lean','--emit-abi',work,'--static-lib',work/'libwm.a')
    replay(body)

try:
    main()
except Exception as error:
    evidence['failures'].append(str(error))
    raise
finally:
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
