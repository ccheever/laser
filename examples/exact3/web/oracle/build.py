"""`./check.sh build`: the fleet's measure of "joined". Assemble every
landed group's K (and the shared files they import) into one unit, as the
combined check does, then verify it with Lean and build it for native64
and wasm32. No test, no Rust build. Exit 0 only when both targets build.

The two targets run side by side. Each one verifies with Lean and then
builds with Lean, the same commands as the joined stage of the combined
check, so a site the prover refuses fails here too.
"""
from concurrent.futures import ThreadPoolExecutor
import csv
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

from join import assemble

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']


def landed():
    with open('GROUPS.tsv') as stream:
        rows = list(csv.DictReader(stream, delimiter='\t'))
    with open('oracle/held.tsv') as stream:
        held = {r['group'] for r in csv.DictReader(stream, delimiter='\t')}
    return [r['group'] for r in rows if Path(r['group']).is_dir() and r['group'] not in held], held


def target(src, dest, name):
    start = time.monotonic()
    verify = subprocess.run([laser, 'verify', str(src), '--target='+name, '--lean', '--json'],
                            capture_output=True, text=True)
    try:
        result = json.loads(verify.stdout)
    except ValueError:
        result = {}
    if verify.returncode or not (result.get('ok') and result.get('lean_certify_ok')
                                 and result.get('verification_mode') == 'lean4'):
        return dict(ok=False, stage='verify', exit=verify.returncode,
                    output=(verify.stdout[-3000:]+verify.stderr[-3000:]))
    args = (['--static-lib', str(dest/'libwebjoined.a'), '--emit-abi', str(dest)] if name == 'native64'
            else ['--target=wasm32', '-o', str(dest/'webjoined.wasm')])
    build = subprocess.run([laser, 'build', str(src), '--release', '--lean', *args],
                           capture_output=True, text=True)
    if build.returncode:
        return dict(ok=False, stage='build', exit=build.returncode,
                    output=build.stdout[-3000:]+build.stderr[-3000:])
    m = re.search(r'(?:LEAN |^  )(\d+)/(\d+)(?: CheckIr sites approved by Lean|\)|,)', build.stdout, re.M)
    approved, total = map(int, m.groups()) if m else (result['lean_approved_sites'], result['lean_total_sites'])
    return dict(ok=True, approved=approved, residual=total-approved,
                seconds=round(time.monotonic()-start))


def main():
    groups, held = landed()
    log = {'compiler_pin': env.get('K_PIN') or env.get('LASER_PIN'), 'groups': groups, 'held': sorted(held)}
    start = time.monotonic()
    base = work/'build'
    if base.exists():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    # Each target builds into its own directory: the native build writes
    # its ABI files beside the source.
    dests = {}
    for name in ('native64', 'wasm32'):
        dests[name] = base/name
        dests[name].mkdir()
        try:
            assemble(groups, dests[name], log if name == "native64" else {})
        except ValueError as error:
            log['seconds'] = round(time.monotonic()-start)
            (work/'build.json').write_text(json.dumps(log, indent=2)+'\n')
            print('join failed:', error, flush=True)
            for line in log.get('conflicts', []):
                print('  ', line, flush=True)
            print('build FAILED in', log['seconds'], 's;', len(groups), 'groups', flush=True)
            sys.exit(1)
    with ThreadPoolExecutor(2) as pool:
        futures = {name: pool.submit(target, dests[name]/'webjoined.lsrk', dests[name], name)
                   for name in dests}
        for name, f in futures.items():
            log[name] = f.result()
            print(name, {k: v for k, v in log[name].items() if k != 'output'}, flush=True)
    log['seconds'] = round(time.monotonic()-start)
    ok = all(log[n]['ok'] for n in dests)
    for name in dests:
        if not log[name]['ok']:
            print(f'{name} {log[name]["stage"]} failed:\n{log[name]["output"]}', flush=True)
    (work/'build.json').write_text(json.dumps(log, indent=2)+'\n')
    print('build', 'ok' if ok else 'FAILED', 'in', log['seconds'], 's;',
          len(groups), 'groups', ('held: '+', '.join(sorted(held))) if held else 'none held', flush=True)
    sys.exit(0 if ok else 1)


if __name__ == '__main__':
    main()
