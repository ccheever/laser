import json, os, platform, re, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
work = Path(os.environ['CAP'])
laser = os.environ['LASER']
sys.path.insert(0, str(root.parent/'oracle'))
import native_report

def run(args, cwd=work):
    p = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if p.returncode:
        print(p.stdout[-2200:])
        p.check_returncode()
    return p.stdout

def source():
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    code = '\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    imports = re.findall('^from .*$', code, re.M)
    return '\n'.join(imports)+'\n'+re.sub('^from .*$', '', code, flags=re.M)

def reference():
    folder = Path(os.environ['RUST_TREE'])/'apple/tool/src/build'
    def lines(name,a,b):
        return ''.join((folder/(name+'.rs')).read_text().splitlines(True)[a-1:b])
    # Standalone bootstrap for the emitter, using the original definitions.
    harness = (lines('captured_inputs',3,7)+lines('swift_link',1068,1076)
        +'fn root()->PathBuf { std::env::current_dir().unwrap() }\n'
        +'mod sharing { use super::*;\n'+lines('sharing',40,105)+'}\n'
        +Path('oracle/reference.rs').read_text()+'fn main(){share(&mut std::io::stdout());}\n')
    (work/'ref.rs').write_text(harness)
    run(['rustc','--edition=2021','ref.rs','-o','ref'])
    return run([work/'ref'])

def replay(data):
    tests = [Path('oracle/replay.lsrk').read_text()]
    for i,line in enumerate(data.splitlines()):
        op,f,part,t,s = line.split('\t')
        tests.append(f'pub fn test_at_{i}() -> bool:\n\treturn at_capture_compare(op: {op}, flags: {f}, part: {part}, text: b{t}, expected: b{s})\n')
    return '\n'.join(tests)

def compile_k(code, flags):
    (work/'capture.lsrk').write_text(code)
    args = ['build','capture.lsrk','--release','--lean']+flags
    log = run([laser]+args)
    match = re.search(r'LEAN (\d+)/(\d+)|(\d+)/(\d+) CheckIr sites approved by Lean',log)
    a,n = [int(v) for v in match.groups() if v]
    return dict(command='laser '+' '.join(args),approved=a,residual=n-a)

def main():
    code = source()
    native = compile_k(code,['--static-lib','libcapture.a','--emit-abi','abi'])
    if sys.argv[1:]==['build']: return
    data = reference()
    if data != Path('oracle/vectors.tsv').read_text(): raise ValueError('Rust vectors changed')
    (work/'replay.lsrk').write_text(code+replay(data))
    n = native_report.run(work,os.environ,'replay.lsrk',len(data.splitlines()))
    result = dict(k_pin=os.environ['K_PIN'],rust_pin=os.environ['EXACT3_PIN'],host=platform.platform(),
        rustc=run(['rustc','--version']).strip(),native=native,
        replay=dict(command=native_report.command('replay.lsrk'),passed=n))
    print(result)
    Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')

if __name__=='__main__': main()
