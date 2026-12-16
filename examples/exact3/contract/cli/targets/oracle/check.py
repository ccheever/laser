"""Stage the group in scratch and compare with the pinned Rust compiler."""
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

here = Path.cwd()
oracle = here / 'oracle'
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
cli = rust / 'contract/cli'
work = Path(env['CARGO_TARGET_DIR']).resolve() / 'cli-targets'
work.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(work)
laser = env['LASER']
version = subprocess.check_output([laser, '--version'], text=True).strip()
pin = re.search(r'git=(\w+)', version)[1]
assert pin == env.get('K_PIN', pin)
evidence = dict(exact3_pin=env.get('EXACT3_PIN') or subprocess.check_output(
    ['git', 'rev-parse', 'HEAD'], cwd=rust, text=True).strip(),
    compiler_pin=pin, host=platform.platform(),
    rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
    rungs={'1': [], '2': [], '3': []})
log = here / 'evidence.json'


def clean(s):
    for path, key in [(laser, 'LASER'), (here, 'GROUP'), (rust, 'RUST_TREE'), (work, 'WORK'), (env['CARGO_TARGET_DIR'], 'CARGO_TARGET_DIR'), (work.parent, 'CARGO_TARGET_DIR')]:
        s = s.replace(str(path), '$'+key)
    return s


def save():
    log.write_text(json.dumps(evidence, indent=2)+'\n')


def suite_counts(item, output):
    suites = re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored', output)
    counts = [sum(int(a[i]) for a in suites) for i in range(3)]
    item.update(passed=counts[0], failed=counts[1], ignored=counts[2])
    item['failures'] = sorted(re.findall(r'^test (.*?) \.\.\. FAILED$',output,re.M))
    item['assigned_passed'] = len(re.findall(r'^test (?:local|providers)::.* \.\.\. ok$',output,re.M))
    if item['name'] in ('stock','integration'):
        dependent = re.split(r'^ +Running unittests src/lib.rs \(.*?exact[-_]agent[-_]mcp', output, maxsplit=1,flags=re.M)
        if len(dependent)==2:
            totals = re.findall(r'test result: .*? (\d+) passed; (\d+) failed;', dependent[1])
            item['dependent_passed'] = sum(int(a) for a,b in totals)
            item['dependent_failed'] = sum(int(b) for a,b in totals)
            item['contract_passed'] = counts[0]-item['dependent_passed']


def run(rung, name, args, cwd=work, negative=False, audit=False):
    print(name, flush=True)
    result = subprocess.run(args, cwd=cwd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / (name+'.log')).write_bytes(result.stdout)
    output = result.stdout.decode(errors='replace')
    item = dict(command=clean(shlex.join(map(str, args))), cwd=clean(str(cwd)),
                name=name, exit=result.returncode)
    if m := re.search(r'(\d+)/(\d+) (?:CheckIr sites approved by Lean|passed \(Native)', output):
        if 'CheckIr sites approved' in m[0]:
            item.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
        else:
            item.update(passed=int(m[1]), total=int(m[2]))
    if m := re.search(r'LEAN (\d+)/(\d+)', output):
        item.update(approved=int(m[1]), residual=int(m[2])-int(m[1]))
    ok = result.returncode == 0
    if name in ('stock','integration','trace','extra'):
        suite_counts(item, output)
        if name in ('stock','integration'):
            if result.returncode==101 and item['failed']:
                item['error'] = clean(output[output.rfind('error:'):].strip())
                ok = True
    if name=='link' or name=='bench_link':
        item['command'] = re.sub(r'(?:-Ldependency=\S+ )+', '$CARGO_ARTIFACT_SEARCH_PATHS ', item['command'])
    if name=='wasm_replay' and ok:
        item['passed'] = int(re.search(r'(\d+) wasm replays passed',output)[1])
    if audit:
        ok = result.returncode in (0,1) and 'unchanged copy passed' in output
    if negative:
        failure = re.search(r'AssertionError.*?(test_cli_targets_\w+)',output,re.S)
        ok = not ok and bool(failure)
        if ok:
            item['caught_by'] = failure[1]
        item['refused'] = ok
    if not ok:
        item['error'] = clean(output[-1800:])
    evidence['rungs'][str(rung)].append(item)
    log.write_text(json.dumps(evidence, indent=2)+'\n')
    if not ok:
        raise SystemExit(item['error'])
    return output


def reference(bench=False):
    metadata = run(2, 'reference', ['cargo', 'build', '--offline', '--locked', '--release',
                   '-p', 'contract', '--lib', '--message-format=json'], rust)
    libraries = {}
    directories = set()
    for line in metadata.splitlines():
        if line.startswith('{'):
            event = json.loads(line)
            for path in event.get('filenames', []):
                directories.add(Path(path).parent)
                if path.endswith('.rlib'):
                    libraries[event['target']['name']] = Path(path)
    paths = sorted(directories)
    if bench:
        shutil.copyfile(oracle/'vectors.tsv',work/'paths.tsv')
        run(2,'bench_link',['rustc','--edition=2024','-O','-Cpanic=abort','-Clto=thin','-Ccodegen-units=2',
                oracle/'bench.rs','--extern','contract='+str(libraries['contract']),
                '--extern','cli_k=libcli_k.rlib',*['-Ldependency='+str(p) for p in paths],'-o','bench'])
        print(run(2,'bench',['./bench']))
        return
    run(2, 'link', ['rustc', '--edition=2024', '-O', '-Cpanic=abort', '-Clto=thin', '-Ccodegen-units=2',
                    oracle/'answers.rs', '--extern', 'contract='+str(libraries['contract']),
                    *['-Ldependency='+str(p) for p in paths], '-o', 'answers'])
    names = set()
    for test in ('local', 'providers'):
        names.update(re.findall(r'"([^"\s]*\.plan)"', (cli/f'tests/preflight/{test}.rs').read_text()))
    return run(2, 'answers', ['./answers', *sorted(names)])


def literal(b):
    return 'b"'+''.join('\\x%02x' % byte for byte in b)+'"'


def replay(vectors):
    src = (oracle/'replay.lsrk').read_text()
    names = re.findall(r'pub fn (test_cli_targets_\w+)\(',src)
    for i, line in enumerate(vectors.splitlines()):
        kind, *args = line.split('\t')
        args = ['' if x=='-' else x for x in args]
        a, b = [literal(bytes.fromhex(x)) for x in args]
        name = f'test_cli_targets_{kind}_{i}'
        names.append(name)
        src += f'\n@export_abi\npub fn {name}() -> bool:\n\tfacets no_gc, fuel\n'
        answer = int.from_bytes(bytes.fromhex(args[1]),'little')
        if kind in ('packages','path','slices','segment','components','target','diagnostic','compile','interface','operations','provider','declarations','hosts','entry','ordered','unknown'):
            expr = f'cli_test_{kind}(src: {a},expected: {b})'
        elif kind=='listed':
            expr = f'cli_preflight_lists({a})=={str(bool(answer)).lower()}'
        elif kind=='covers':
            expr = f'cli_targets_covers({a})=={str(bool(answer)).lower()}'
        elif kind=='range':
            data=bytes.fromhex(args[0])
            at=4+int.from_bytes(data[:4],'little')
            expr=f'cli_targets_satisfies(version: {literal(data[4:at])},range: {literal(data[at+4:])})=={answer}'
        elif kind=='refusal':
            expr = f'cli_has_manifest_refusal({a})=={str(bool(answer)).lower()}'
        elif kind=='primary':
            expr = f'cli_primary_component_unit({a})=={answer}'
        elif kind=='implements':
            expr = f'cli_targets_implemented({a})=={answer}'
        elif kind=='portable':
            text = bytes.fromhex(args[0])
            expr = f'cli_targets_portable_relative({literal(text[1:])},{str(bool(text[0])).lower()})=={str(bool(answer)).lower()}'
        else:
            raise ValueError(kind)
        src += f'\treturn {expr}\n'
    assert names
    return src, names
