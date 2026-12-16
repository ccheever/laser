"""Replay committed answers, independently re-harvest them, and check the ABI."""
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
from replay import render, lit

root = Path.cwd()
oracle = root / 'oracle'
env = os.environ
laser = env['LASER']
work = Path(tempfile.mkdtemp(prefix='run_', dir=env['TMPDIR']))
tree = Path(env.get('RUST_TREE', '.')).resolve()
mode = sys.argv[1] if len(sys.argv) > 1 else 'all'
report = dict(host=platform.platform(), compiler=env.get('K_PIN') or env['LASER_PIN'],
              exact3=env['EXACT3_PIN'], commands=[])


def run(*args, cwd=work, reject=False, stdin=None):
    args = list(map(str, args))
    proc = subprocess.run(args, cwd=cwd, text=True, capture_output=True, input=stdin)
    cmd = ' '.join(args).replace(str(work), '$WORK').replace(str(root), '.').replace(laser, '$LASER').replace(str(root.parent), '$EXACT3')
    report['commands'].append(dict(cmd=cmd, exit=proc.returncode))
    if bool(proc.returncode) != reject:
        print(proc.stdout[-3000:], proc.stderr[-3000:], file=sys.stderr)
        raise RuntimeError(cmd)
    return proc.stdout


def link(source, binary, *extra, crates=()):
    # One scratch directory belongs to one oracle invocation and one Rust pin.
    # All helpers link the same release artifacts. Do not reacquire Cargo's
    # workspace lock between each pair of helpers.
    if (work/'flags').exists():
        run('rustc', oracle / source, '@flags', *extra, '-o', binary)
        return
    raw = run('cargo', 'build', '--offline', '--locked', '--release', '-p', 'exact-cli',
              '--lib', '--message-format=json', cwd=tree)
    libs = {}
    paths = set()
    for a in map(json.loads, raw.splitlines()):
        if a['reason'] == 'compiler-artifact':
            if a['target']['kind']==['custom-build'] and Path(a['target']['src_path'])==tree/'cli/build.rs':
                (work/'rust-builder').write_text(a['filenames'][0])
            for name in a['filenames']:
                if name.endswith(('.rlib', '.so', '.dylib')):
                    paths.add(Path(name).parent)
                    # Cargo emits both the build-script and runtime copies
                    # of serde, serde_json and exact_schema in arbitrary order.
                    # Use the release copy, matching the handler's dependencies.
                    if a['profile']['opt_level'] == '3':
                        libs[a['target']['name']] = name
    flags = ['--edition=2021', '-O', '-Cpanic=abort']
    for path in sorted(paths):
        flags.extend(['-L', str(path)])
    for crate in ('exact_cli', 'serde_json', 'exact_diag', 'exact_op', *crates):
        flags.extend(['--extern', crate + '=' + libs[crate]])
    (work / 'flags').write_text('\n'.join(flags) + '\n')
    run('rustc', oracle / source, '@flags', *extra, '-o', binary)


def harvest():
    assert (tree / 'cli/Cargo.toml').is_file(), 'set RUST_TREE to the Exact3 pin'
    report['rustc'] = run('rustc', '--version').strip()
    link('harvest.rs', 'harvest')
    run(work / 'harvest')
    for name in ['words.tsv','cases.jsonl','grammar.bin','extra.bin','summary.json','top.txt','page.md']:
        if mode == 'capture' and not (oracle / name).exists():
            shutil.copyfile(work / name, oracle / name)
        assert (work / name).read_bytes() == (oracle / name).read_bytes(), name


def word_tests():
    checks = (oracle / 'word_test.lsrk').read_text()
    words = (oracle / 'words.tsv').read_text().splitlines()
    for i, row in enumerate(words + ['0\t3\t', '1\t4\t', '2\t2\t', '3\t2\t', '4\t0\t']):
        f, t, word = row.split('\t')
        checks += f'pub fn test_xcli_word_{i}() -> bool:\n'
        checks += f'\treturn xcli_check_word(family: {f}, tag: {t}, expected: b"{word}")\n'
    return checks


def replay(body, tests, reject=False):
    (work / 'replay.lsrk').write_text(body + '\n' + tests)
    out = json.loads(run(laser, 'test', 'replay.lsrk', '--pilot-fuel', '200000000',
                         '--native-timeout-ms', '3600000', '--json', reject=reject))
    assert set(out['arms']) == {'native-o3', 'native-asan-ubsan', 'pilot'} and not out['fuel_exhausted']
    assert out['test_report_version']==2 and not out['entry_errors']
    assert [(e['path'],e['status']) for e in out['entries']]==[('replay.lsrk','complete')]
    assert len(out['entries'][0]['tests'])==out['passed']+out['failed']
    if reject:
        assert out['failed'] and not out['ok']
    else:
        assert out['ok'] and out['passed'] and not out['failed']
    return out


def build(body):
    (work / 'manual.lsrk').write_text(body)
    b = json.loads(run(laser, 'build', 'manual.lsrk', '--release', '--lean', '--emit-abi',
                       'abi', '--static-lib', 'libmanual.a', '--json'))
    assert b['ok'] and b['verification_mode'] == 'lean4'
    report['lean'] = dict(approved=b['lean_approved'], residual=b['lean_total']-b['lean_approved'],
                          modules=b.get('modules',1))


def stage(with_page):
    shutil.copyfile(root/'shared.lsrk', work/'shared.lsrk')
    imports = 'from "shared.lsrk" import XcliOp, XcliArg, XcliTarget\n'
    table = (root/'manual/grammar.lsrk').read_text().splitlines()
    assert table[-1] == 'const XCLI_GRAMMAR: Slice[u8]='+lit((oracle/'grammar.bin').read_bytes())
    files = ['grammar', 'words', 'spec', 'help']
    if with_page:
        vendor = root/'vendor/base'
        if mode!='replay':
            info = run('python3', root.parent/'base/refresh.py', 'vendor/base', cwd=root)
            report['base'] = info.replace(str(root)+'/', '').splitlines()
        for path in vendor.glob('*.lsrk'):
            shutil.copy(path, work / path.name)
        files.append('reference')
        imports += 'from "json.lsrk" import base_json_pretty\n'
    return imports + '\n'.join((root/'manual'/(name+'.lsrk')).read_text() for name in files)


def wasm():
    exports = ['word','usage','writes','top','verb','parser_refusals','total_bytes','page']
    flags = [v for name in exports for v in ['--wasm-export', 'laser_xcli_'+name]]
    b = json.loads(run(laser, 'build', 'manual.lsrk', '--release', '--lean', '--target=wasm32', *flags, '--json'))
    assert b['ok'] and b['verification_mode'] == 'lean4'
    report['wasm32'] = dict(approved=b['lean_approved'], residual=b['lean_total']-b['lean_approved'],
                            calls=int(run('node', oracle/'wasm.mjs')))


def mutations(body):
    seeds = [
        ('writes', 'op.effects)!=0', 'op.effects)==0'),
        ('usage', 'b" [host]"', 'b" <host>"'),
        ('target', 'target.required!=0', 'target.required==0'),
        ('argument', 'arg.positional==0', 'arg.positional!=0'),
        ('flags', 'b" [--"', 'b" [x-"'),
        ('top', 'b"exact: Exact', 'b"exact: exact'),
        ('width', '&192)!=128', '&192)==128'),
        ('host', 'b"Hosts: the', 'b"Hosts: an'),
        ('verb', 'b"Arguments:', 'b"Args:'),
        ('refusals', 'offsets[i]=xcli_elem', 'offsets[i]=1+xcli_elem'),
        ('total', 'return total\n', 'return total+1\n'),
        ('invalid-schema', 'if used<0: return used', 'if used<0: return -1'),
        ('links', '](../diag/REFERENCE.md#', '](../diag/REFERENCE.md?'),
        ('page', 'if used<0: return used', 'if used<0: return 0'),
    ]
    report['mutations'] = []
    words = (root/'manual/words.lsrk').read_text()
    for line in (oracle/'words.tsv').read_text().splitlines():
        word = line.split('\t')[-1]
        before = 'text: b"' + word + '"'
        assert words.count(before)==1
        replay(words.replace(before, 'text: b"?"'), word_tests(), True)
        report['mutations'].append(word)
    for label, before, after in seeds:
        with_page = label in ('links', 'page', 'invalid-schema')
        src = body if with_page else stage(False)
        assert src.count(before) == 1, before
        replay(src.replace(before, after), render(oracle, with_page), True)
        report['mutations'].append(label)


def main():
    if mode not in ('k','replay','core','words'):
        harvest()
    if mode == 'words':
        replay((root/'manual/words.lsrk').read_text(), word_tests())
        return
    body = stage(mode!='core')
    if mode in ('core','replay'):
        replay(body, word_tests()+render(oracle, mode!='core'))
        return
    build(body)
    if mode == 'bench':
        from bench import measure
        measure(work, oracle, link)
        return
    report['tests'] = replay(body, word_tests()+render(oracle))
    print(report['lean'], report['tests'], flush=True)
    wasm()
    if mode == 'k':
        print(report['wasm32'])
        return
    from integration import integration, probe
    report['adapter_skips_refused'] = probe(oracle, work, link, run)
    report['generated'] = json.loads((oracle/'generated.json').read_text())
    if mode == 'probe':
        print('adapter entry bypasses refused:', report['adapter_skips_refused'])
        return
    if mode == 'all':
        from join import stitch,groups
        combined = work/'combined'
        combined.mkdir()
        # The stock suite runs between building the K ABI and installing
        # its Rust adapters. Retain matching inputs across that interval.
        frozen = work/'tree'/'examples'/'exact3'/'cli'
        shutil.copytree(root, frozen, ignore=shutil.ignore_patterns('__pycache__'))
        for base, actual in [(frozen.parent,root.parent),(frozen.parents[2],root.parents[2])]:
            for child in actual.iterdir():
                if child.is_dir() and child.name!='.git' and not (base/child.name).exists():
                    (base/child.name).symlink_to(child, target_is_directory=True)
        paths, pending = stitch(combined, groups(frozen), frozen)
        command = [laser, 'build', 'joined.lsrk', '--release', '--lean', '--emit-abi',
                   'abi', '--static-lib', 'libmanual.a', '--json']
        linked = json.loads(run(*command, cwd=combined))
        assert linked['ok'] and linked['verification_mode']=='lean4'
        report['integrated_lean'] = dict(approved=linked['lean_approved'],
            residual=linked['lean_total']-linked['lean_approved'],sources=paths,pending=pending)
        report['integration'] = integration(frozen/'oracle', combined, tree)
    mutations(body)
    print('refused', len(report['mutations']), flush=True)
    (root / 'evidence.json').write_text(json.dumps(report, indent=2) + '\n')
    if mode == 'all' and any(not r['passed'] or r['exit'] or not r.get('same_test_outcomes', True) for suite in report['integration'].values()
                             for r in suite.values()):
        sys.exit(1)


if __name__ == '__main__':
    if mode not in ('k','bench','all','core','words','capture','probe','replay'):
        sys.exit('unknown check mode')
    try:
        main()
    except Exception:
        print('Work directory:', work, file=sys.stderr)
        raise
    else:
        shutil.rmtree(work)
