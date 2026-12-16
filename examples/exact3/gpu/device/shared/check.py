"""Checks the published K forms from a separate consumer.

The consumer imports every public name from the shared files it was
copied beside, exports a host wrapper (gdp_NAME) for every public
function, and holds the tests in shared/tests. Stages:
  1. laser test on every native arm (native -O3, ASan/UBSan, Pilot);
  2. Lean verify on native64 and wasm32, and the tests again in Wasm;
  3. probe.rs: the wrappers against the stock Rust crate (handle rules
     against Rust's validator, every command's bytes against Rust's
     encode, key order against Rust's derived order).
Writes shared/evidence.json from what ran. Arguments: the stock
exact_gpu_device rlib and the directories of its dependencies, as
cargo's JSON messages name them (stage 3), after
`trial` for one kmutate trial (stages 1 and 3, no evidence written), or
`tests` alone for stage 1."""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
files = ['handle.lsrk', 'shader_key.lsrk', 'command.lsrk']


def public(text):
    return re.findall(r'^pub (?:record|fn) (\w+)', text, re.M)


def wrappers(text):
    out = []
    for m in re.finditer(r'^pub fn (gd_\w+)\((.*)\) -> (.+):$', text, re.M):
        name, params, ret = m.groups()
        args = []
        for item in params.split(',') if params.strip() else []:
            item = item.strip()
            edit = item.startswith('edit ')
            label = item.split(':')[0].replace('edit ', '').strip()
            args.append(('edit ' if edit else '') + label + ':')
        out.append(f'pub fn gdp_{name[3:]}({params}) -> {ret}:\n\treturn {name}({",".join(args)})\n')
    return out


def consumer():
    lines, body = [], []
    for f in files:
        text = (here / f).read_text()
        lines.append(f'from "{f}" import {", ".join(public(text))}')
        body += wrappers(text)
    tests = [(here / 'tests' / f).read_text() for f in files if (here / 'tests' / f).exists()]
    return '\n'.join(lines) + '\n\n' + '\n'.join(body) + '\n' + '\n'.join(tests)


def main():
    report = dict(compiler_pin=os.environ['K_PIN'], inputs={})
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as d:
        d = Path(d)
        for f in files:
            shutil.copyfile(here / f, d / f)
            report['inputs'][f] = hashlib.sha256((here / f).read_bytes()).hexdigest()
        body = consumer()
        (d / 'consumer.lsrk').write_text(body)
        report['consumer'] = hashlib.sha256(body.encode()).hexdigest()

        def laser(*args):
            p = subprocess.run([os.environ['LASER'], *args], cwd=d, text=True, capture_output=True,
                               env={**os.environ, 'TMPDIR': str(d)})
            if p.returncode:
                print((p.stdout + p.stderr)[-4000:])
                raise SystemExit(1)
            return p.stdout

        tests = body.count('pub fn test_')
        result = json.loads(laser('test', 'consumer.lsrk', '--json'))
        assert result['ok'] and result['failed'] == 0 and result['passed'] == tests > 0, result
        assert set(result['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'}, result['arms']
        print(f"{result['passed']} of {tests} shared tests passed on {', '.join(sorted(result['arms']))}", flush=True)
        report.update(tests=tests, passed=result['passed'], arms=sorted(result['arms']))
        if sys.argv[1:] == ["tests"]:
            return
        trial = sys.argv[1] == 'trial'
        if trial:
            # One kmutate trial: the tests above and the probe below.
            sys.argv.pop(1)
        # verify counts the sites of the file it is given, not its imports.
        report['lean'] = {}
        for target in [] if trial else ['native64', 'wasm32']:
            for f in files + ['consumer.lsrk']:
                v = json.loads(laser('verify', f, '--lean', '--target=' + target, '--json'))
                assert v['ok'] and v['lean_certify_ok'], v
                report['lean'][f'{f} {target}'] = dict(approved=v['lean_approved_sites'], residual=v['lean_total_sites'] - v['lean_approved_sites'])
            approved = sum(x['approved'] for n, x in report['lean'].items() if n.endswith(target))
            residual = sum(x['residual'] for n, x in report['lean'].items() if n.endswith(target))
            print(f"Lean {target}: {approved} approved, {residual} residual over {len(files) + 1} files", flush=True)
        if not trial:
            laser('build', 'consumer.lsrk', '--lean', '--release', '--target=wasm32', '-o', 'consumer.wasm')
            wasm = subprocess.run(['node', '-e', WASM, str(d / 'consumer.wasm')], check=True, text=True,
                                  capture_output=True).stdout.split()
            report['wasm'] = int(wasm[0])
            assert report['wasm'] == tests, wasm
            print(f'{report["wasm"]} of {tests} shared tests passed in Wasm', flush=True)
        laser('build', 'consumer.lsrk', '--release', '--lean', '--emit-abi', '.', '--static-lib', 'libconsumer.a')
        rlib, deps = sys.argv[1], sys.argv[2:]
        shutil.copyfile(here / 'probe.rs', d / 'probe.rs')
        subprocess.run(['rustc', '--edition=2021', '-O', 'probe.rs', '--extern', f'exact_gpu_device={rlib}',
                        *[a for x in deps for a in ('-L', f'dependency={x}')],
                        '-L', 'native=.', '-l', 'static=consumer', '-o', 'probe'],
                       cwd=d, check=True)
        out = subprocess.run([str(d / 'probe')], cwd=d, check=True, text=True, stdout=subprocess.PIPE).stdout
        print(out, end='', flush=True)
        report['probe'] = out.splitlines()
        if trial:
            return
    (here / 'evidence.json').write_text(json.dumps(report, indent=2) + '\n')


WASM = r'''
const fs=require("node:fs");
const m=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[1]))).exports;
const p=Number(m.__heap_base.value);
m.memory.grow(1);
let n=0;
for(const name of Object.keys(m).filter(x=>x.startsWith("laser_test_"))){
  if(m[name](p)||!new Uint8Array(m.memory.buffer)[p])throw Error(name);
  n++;
}
console.log(n);
'''

if __name__ == '__main__':
    main()
