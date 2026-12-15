import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR']).resolve()
laser = env['LASER']
mode = (sys.argv[1:] or ['check'])[0]
evidence = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
commands = []

def run(*args, reject=False, **kw):
    cmd = ' '.join(map(str,args)).replace(str(work),'$TMPDIR').replace(laser,'$LASER')
    if env.get('RUST_TREE'):
        cmd = cmd.replace(env['RUST_TREE'],'$RUST_TREE')
    commands.append(cmd)
    print(cmd[:160],flush=True)
    res = subprocess.run(args, text=True, capture_output=True, **kw)
    if bool(res.returncode) != reject:
        raise RuntimeError(res.stdout[-1800:]+res.stderr[-3000:])
    return res.stdout

def harvest():
    root = Path(env['RUST_TREE'])/'web'
    def body(file, name):
        src = (root/'src'/file).read_text()
        at = src.index('pub(crate) fn '+name+'(')
        return src[at:src.index('\n}',at)+2]+'\n'
    (work/'reference.rs').write_text('mod projection {\n'+body('projection.rs','escape')+'}\n'
                                     +body('window_mode.rs','attribute'))
    shutil.copy(root/'tests/mode_pins.rs',work)
    shutil.copy('oracle/harvest.rs',work)
    run('rustc','--edition=2021',work/'harvest.rs','-o',work/'harvest')
    raw = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest': path.write_text(raw)
    assert path.read_text()==raw

def literal(x):
    if x.startswith('x'):
        return 'b"'+''.join('\\x%02x'%c for c in bytes.fromhex(x[1:]))+'"'
    return x[1:]

def replay(src, rows):
    tests = []
    for i,row in enumerate(rows):
        name,*args,answer = row.split('\t')
        params = re.search('fn '+name+r'\((.*?)\)',src)[1].split(',')
        args = [p.split(':')[0].strip()+':'+literal(a) for p,a in zip(params,args)]
        text = answer.startswith('x')
        size = len(answer)//2 if text else 0
        prefix = f'{name}('+', '.join(args)+', edit dst:buf.as_mut_slice().take_mut('
        lines = [f'pub fn test_web_modes_{i}() -> bool:', 'facets fuel',
                 f'var buf: FixedArray[u8,{max(1,size)}]=fixed_new()']
        if size:
            lines.append(f'if {prefix}{size-1}))!=-1: return false')
        lines.append(f'let n={prefix}{size}))')
        if text:
            lines.append(f'return n=={size} and buf.as_slice().eq_at(0,{literal(answer)})')
        else:
            lines.append(f'return n=={literal(answer)}')
        tests.append('\n\t'.join(lines))
    return src+'\n'+'\n\n'.join(tests)+'\n'

def main():
    for path in Path('vendor/base').glob('*.lsrk'):
        shutil.copy(path,work)
    shutil.copy('../types.lsrk',work)
    src = (work/'webmodes.lsrk')
    src.write_text(Path('bytes.lsrk').read_text())
    evidence['rung1'] = {'commands':commands}
    for target in ['native64','wasm32']:
        flags = ['--static-lib',work/'libwebmodes.a','--emit-abi',work] if target=='native64' else ['--target=wasm32','-o',work/'modes.wasm']
        log = run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
        evidence['rung1'][target]=dict(approved=a,residual=t-a)
    evidence['rung1']['commands']=commands.copy()
    commands.clear()
    if mode!='k':
        evidence['rustc']=run('rustc','--version').strip()
        harvest()
    rows = Path('oracle/vectors.tsv').read_text().splitlines()
    cases = work/'cases.lsrk'
    program = replay(src.read_text(),rows)
    cases.write_text(program)
    result=json.loads(run(laser,'test',cases,'--json'))
    print(result)
    assert result['ok'] and result['passed']==len(rows)
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    cases.write_text(program.replace('b"&amp;"','b"&amp"'))
    assert json.loads(run(laser,'test',cases,'--json',reject=True))['failed']
    evidence['rung2']=dict(commands=commands,passed=result['passed'],arms=result['arms'],mutations=1)
    if mode!='k': Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
