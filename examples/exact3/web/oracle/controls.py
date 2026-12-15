"""Reproduce the observed integration failures in the original Cargo packages."""
from pathlib import Path
import json
import os
import re
import shutil
import subprocess


def errors(text):
    return set(re.findall(r'(?m)^---- (\S+) stdout ----$', text))


def location_differences(prior, output):
    def sites(text):
        return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$", text))
    linked, stock = sites(prior), sites(output)
    return sorted(case for case in errors(prior)
                  if not linked.get(case) or linked[case] != stock.get(case))


def compare(work, env, runner, clean):
    tree = work/'controls'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'], tree, symlinks=True,
                    ignore=shutil.ignore_patterns('.git', 'target'))
    report = {}
    for package in ('exact-static-web', 'exact-web-routes-check'):
        prior = (work/('linked-'+package+'.log')).read_text()
        failed = errors(prior)
        if not failed:
            continue
        targets = sorted(set(re.findall(r'-p '+package+r' (--lib|--test [\w-]+)`', prior)))
        args = [word for target in targets for word in target.split()]
        assert args
        cmd = runner+['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '--manifest-path',
                      str(tree/'Cargo.toml'), '-p', package, *args, '--', '--exact', *sorted(failed)]
        log = work/('stock-'+package+'.log')
        with log.open('w') as stream:
            p = subprocess.run(cmd, env=env, stdout=stream, stderr=subprocess.STDOUT)
        output = log.read_text()
        stock = errors(output)
        print(package, len(failed), 'linked,', len(stock), 'stock, difference', stock ^ failed, flush=True)
        path = Path('oracle/failures')/('stock-'+package+'.txt')
        detail = clean(output[output.find('     Running '):] if '     Running ' in output else output)
        path.write_text('\n'.join(line.rstrip() for line in detail.splitlines()).rstrip()+'\n')
        report[package] = dict(command=clean(' '.join(cmd)), exit=p.returncode,
                               linked=len(failed), stock=len(stock), only_linked=sorted(failed-stock),
                               only_stock=sorted(stock-failed), output=str(path),
                               location_differences=location_differences(prior, output))
    Path('stock.json').write_text(json.dumps(report,indent=2)+'\n')
    if any(r['only_linked'] or r['only_stock'] or r['location_differences'] for r in report.values()):
        raise RuntimeError('The stock and linked failures differ')


if __name__ == '__main__':
    work = Path(os.environ['TMPDIR']).resolve()
    env = dict(os.environ, CARGO_PROFILE_TEST_DEBUG='0', TMPDIR=str(work), RUST_TEST_THREADS='2',
               CARGO_TARGET_DIR=str(Path(os.environ['CARGO_TARGET_DIR']).resolve()),
               NODE_OPTIONS='--require="'+str(Path('oracle/tempdir.cjs').resolve())+'"',
               CARGO_NET_OFFLINE='true')
    runner = ['python3', '-B', 'oracle/offline.py'] if env.get('WEB_NO_NETWORK') == '1' else []
    def clean(s):
        for name in ('TMPDIR', 'CARGO_TARGET_DIR', 'RUST_TREE', 'HOME'):
            s = s.replace(env[name], '$'+name)
        return s
    compare(work, env, runner, clean)
