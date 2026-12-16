from pathlib import Path
import json, os, platform, re, shutil, struct, subprocess, sys

root = Path.cwd()
work = Path(os.environ['AT_WORK']).resolve()
tree = work / 'exact3'
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
native = os.environ.copy()
if platform.system() == 'Darwin':
    sdk = sorted(Path('/Library/Developer/CommandLineTools/SDKs').glob('MacOSX26*.sdk'))
    if sdk:
        native.update(SDKROOT=str(sdk[-1]), CLANG_NO_DEFAULT_CONFIG="1")

def run(args, cwd=work, env=None):
    r = subprocess.run(args, cwd=cwd, env=env, capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f'{args} exit {r.returncode}\n{r.stdout[-2500:]}\n{r.stderr[-3000:]}')
    return r.stdout, r.stderr

def prepare():
    if rust == tree or rust in tree.parents or tree in rust.parents:
        raise ValueError("scratch and Rust must be separate")
    if not tree.exists():
        shutil.copytree(rust, tree, symlinks=True, ignore=lambda p, names:
                        {'.git','target'} if Path(p)==rust else set())
        run(['git','init','-q'],tree)
    examples = tree/'apple/tool/examples'
    examples.mkdir(exist_ok=True)
    tests = rust/'apple/tool/tests'
    style = (tests/'text_styles.rs').read_text()
    snippet = style[style.index('const TEXT:'):style.index('fn fixture(')].replace('#[test]','')
    for anchor, var in [('assert!(compare(&good)', 'good'), ('assert!(compare(&row)', 'row'),
                        ('assert_eq!(\n        style_mismatches(&missing)', 'missing')]:
        assert snippet.count(anchor)==1
        snippet=snippet.replace(anchor,'observe(&'+var+');\n    '+anchor)
    (examples/'style.in').write_text(snippet)
    shutil.copyfile('oracle/harvest.rs',examples/'appearance_oracle.rs')

def literal(s):
    return 'b"'+''.join('\\x%02x'%x for x in s)+'"'

def bits(n):
    if type(n) not in (float,int): return 'f64_from_bits(0x7ff8000000000000)'
    return 'f64_from_bits(0x'+struct.pack('>d',n).hex()+')'

def assertion(row):
    op,v,want,names=row
    assert op=='style'
    fields='weight expectedWeight alignment expectedAlignment kernelWidth labelWidth expectedWidth expectedFrameWidth'
    args = [bits(v.get(k)) for k in fields.split()]
    t,e=v.get('text'),v.get('expectedText')
    args += [str('expectedFrameWidth' in v).lower(), str(isinstance(t,str) and isinstance(e,str)).lower()]
    args += [literal(s.encode() if isinstance(s,str) else b'') for s in [t,e]]
    labels='weight wanted alignment align kernel label width frame has_frame has_text text expected'
    return 'at_appearance_style('+', '.join(k+': '+a for k,a in zip(labels.split(),args))+')=='+str(want)

def source():
    return '\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())

def replay(rows):
    return ''.join(f'\n@export_abi\npub fn test_at_appearance_{i}() -> bool:\n\treturn {assertion(row)}\n'
                   for i,row in enumerate(rows))

def build(name, options):
    args=['build',name,'--release','--lean']+options
    a,b=run([laser]+args,env=native)
    m=re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',a+b)
    if not m: raise RuntimeError(a+b)
    passed,total=[int(n) for n in m.groups() if n]
    return dict(command='laser '+' '.join(args),approved=passed,residual=total-passed)

def main():
    mode=sys.argv[1:]
    vectors=Path('oracle/vectors.jsonl')
    evidence=dict(compiler_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],
                  host=platform.platform(),rustc=run(['rustc','--version'])[0].strip())
    program=source()
    (work/'appearance.lsrk').write_text(program)
    evidence['native']=build('appearance.lsrk',['--static-lib','libappearance.a','--emit-abi','abi'])
    if mode!=['build']:
        prepare()
        cmd='cargo run --offline --locked -p exact-apple-tool --example appearance_oracle'
        data=run(cmd.split(),tree)[0]
        if mode==['record']: vectors.write_text(data)
        if vectors.read_text()!=data: raise RuntimeError('oracle vectors differ')
        evidence['harvest']=cmd
    rows=list(map(json.loads,vectors.read_text().splitlines()))
    (work/'cases.lsrk').write_text(program+replay(rows))
    report=json.loads(run([laser,'test','cases.lsrk','--json'],env=native)[0])
    assert report['ok'] and report['passed']==len(rows) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['replay']=dict(command='laser test cases.lsrk --json',passed=report['passed'])
    evidence['wasm']=build('cases.lsrk',['--target=wasm32','-o','cases.wasm'])
    run(['node',root/'../oracle/wasm.js','cases.wasm',str(len(rows))])
    evidence['wasm']['passed']=len(rows)
    print(evidence,flush=True)
    if mode!=['build']: Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__': main()
