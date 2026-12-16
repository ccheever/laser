"""Run the lead's stock comparison and binding audit, keeping failing cases."""
import json
import os
import re
import subprocess
import shutil
import sys
import tempfile
from pathlib import Path

from assembly import assemble


def joined(root, target, report, run, sha):
    work = target / 'xtc'
    tmp = work / 'tmp'
    tmp.mkdir(exist_ok=True)
    third = report['rungs']['3']
    third.update(status='failed', passed=False)
    third['source_sha256'] = sha(assemble(root, work).encode())
    laser = os.environ['LASER']
    run(3, [laser, 'verify', 'xtc.lsrk', '--lean'], directory=work)
    build = run(3, [laser, 'build', 'xtc.lsrk', '--release', '--lean',
                    '--emit-abi', '.', '--static-lib', 'libxtc.a'], directory=work)
    approved, sites = map(int, re.search(r'LEAN (\d+)/(\d+)', build).groups())
    third.update(approved=approved, residual=sites-approved)

    env = dict(os.environ, TMPDIR=str(tmp))
    env.setdefault('XTC_SESSION_TMP', str(target.parent))
    env.setdefault('CARGO_PROFILE_DEV_DEBUG', '0')
    env.setdefault('CARGO_PROFILE_TEST_DEBUG', '0')
    adapter = root / 'oracle/adapter/run.py'
    # The archive suite enumerates tracked inputs using git ls-files.
    # An exported pin has no index. Supply the same scratch index as
    # the overlay while keeping unmodified stock sources and bindings.
    original = Path(env['RUST_TREE']).resolve()
    with tempfile.TemporaryDirectory(dir=tmp) as folder:
        third['scratch_index'] = not (original/'.git').exists()
        if third['scratch_index']:
            tree = Path(folder)/'stock'
            shutil.copytree(original, tree, symlinks=True, copy_function=shutil.copy,
                            ignore=shutil.ignore_patterns('.git', 'target', '__pycache__'))
            run(3, ['git', 'init', '-q'], directory=tree)
            run(3, ['git', 'add', '-f', '.'], directory=tree)
            env['RUST_TREE'] = str(tree)
            # archive.rs embeds CARGO_MANIFEST_DIR. A build shared with
            # another export can otherwise launch that export's pack_test.py.
            cmd = ['cargo', 'test', '--offline', '--locked', '--no-run',
                   '-p', 'exact-toolchain', '--test', 'archive', '--message-format=json']
            build = subprocess.run(cmd, cwd=tree, env=env, capture_output=True, text=True)
            third['commands'].append(dict(command=' '.join(cmd), exit=build.returncode))
            if build.returncode:
                raise RuntimeError(build.stderr[-1200:])
            artifacts = [json.loads(line) for line in build.stdout.splitlines()]
            exe, = [Path(r['executable']) for r in artifacts if r.get('executable')
                    and r['target']['name']=='archive' and 'test' in r['target']['kind']]
            if os.fsencode(tree/'toolchain') not in exe.read_bytes():
                raise RuntimeError('stock archive executable did not embed this scratch manifest')
            third['stock_manifest_checked'] = True
        result = subprocess.run([sys.executable, '-B', adapter, 'exact-cli'], cwd=work,
                                capture_output=True, text=True, env=env)
    third['commands'].append(dict(command='python3 -B $CRATE/oracle/adapter/run.py exact-cli',
                                  exit=result.returncode, adapter_sha256=sha(adapter.read_bytes())))
    exports = set(re.findall(r'@export_abi\s+pub fn (xtc_\w+)\(',
                  '\n'.join(p.read_text() for p in (root / 'transport').glob('*.lsrk'))))
    for line in result.stdout.splitlines():
        row = json.loads(line)
        crate = row['command'].split()[-1]
        symbols = {k:v for k,v in row['symbols'].items() if k in exports}
        item = third[crate] = {k:row[k] for k in (
            'command', 'exit', 'passed', 'failed', 'ignored', 'artifact_sha256',
            'stock', 'matches_stock', 'failed_names')}
        item['transport_calls'] = symbols
        item['stock_call_bytes'] = (work / (crate + '.stock.symbols')).stat().st_size
        if row['failed'] or not row['passed'] or not row['matches_stock']:
            for side in ('', '.stock'):
                log = (work / (crate + side + '.log')).read_text(errors='replace')
                details = re.findall(r'^---- .*? stdout ----\n(.*?)(?=^---- |^failures:|^test result:)',log,re.M|re.S)
                item['output'+side] = details or [log[-1500:]]
        if crate == 'exact-toolchain':
            item['unreached'] = sorted(exports - symbols.keys())
            third['joined_unreached'] = row['unreached']
            third['joined_reached'] = len(row['symbols'])
            third['fetch_test'] = row['fetch_test']
            third['binding_controls'] = row['binding_controls']
            if 'archive_case_error' in row:
                item['case_error'] = row['archive_case_error']
        print(crate, row['passed'], 'passed,', row['failed'], 'failed,',
              sum(symbols.values()), 'transport calls', flush=True)
    third['matches_stock'] = all(third.get(c,{}).get('matches_stock',False)
                                 for c in ('exact-toolchain','exact-cli'))
    if result.returncode:
        raise RuntimeError('joined audit failed\n'+result.stderr[-1300:])
    assert not third['exact-toolchain']['unreached']
    results = (third['exact-toolchain'], third['exact-cli'])
    for item in results:
        assert item['passed'] and item['transport_calls']
        assert item['matches_stock'] and item['stock_call_bytes'] == 0
    assert results[0]['artifact_sha256'] == results[1]['artifact_sha256']
    third['passed'] = all(item['failed'] == 0 for item in results)
    third['status'] = ('joined Unix overlay with residual Rust bodies' if third['passed']
                       else 'blocked by matching unmodified Rust failure')
