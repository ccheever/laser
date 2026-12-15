"""Measure the same unmodified publication tests on stock and linked web."""
import csv
import hashlib
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import time

import integrate

work = integrate.work
out = work/'publication-cost'
env = dict(integrate.env, CARGO_TARGET_DIR=str(Path(os.environ['CARGO_TARGET_DIR'])/'control'))
cases = {
    'modal_derive': ('modal_and_root_numeric_derive_publish', ['release.html','dev.html']),
    'state_inputs': ('activation_initializers_publish_in_runner_order', ['state.html']),
}
cmd = ['cargo','test','--offline','--locked','--no-run','--message-format=json',
       '--config','profile.test.package.exact-static-web.opt-level=3',
       '-p','exact-static-web','--test','modal_derive','--test','state_inputs']


def build(arm):
    dst = out/arm
    dst.mkdir(parents=True, exist_ok=True)
    print(arm, *cmd, flush=True)
    # Cargo can reuse the stock build script across two copies of a package.
    build_env = env if arm=='stock' else integrate.env
    child = subprocess.run(cmd, cwd=work/arm, env=build_env, text=True, stdout=subprocess.PIPE)
    (dst/'cargo.jsonl').write_text(child.stdout)
    if child.returncode:
        for line in child.stdout.splitlines():
            r=json.loads(line)
            if 'message' in r:
                print(r['message']['rendered'],file=sys.stderr)
    child.check_returncode()
    collect(arm)


def collect(arm):
    dst = out/arm
    paths = {}
    for line in (dst/'cargo.jsonl').read_text().splitlines():
        data = json.loads(line)
        if data['reason'] == 'compiler-artifact' and data['target']['name'] in ('exact_static_web', *cases):
            assert data['profile']['opt_level']=='3'
        if data.get('executable') and data['target']['name'] in cases:
            paths[data['target']['name']] = data['executable']
    assert set(paths) == set(cases)
    for name, exe in paths.items():
        shutil.copy2(exe, dst/name)


def sample(arm, name, warm=False):
    dst = out/arm
    test, files = cases[name]
    e = dict(env, EXACT_MODAL_OUTPUT=str(dst), EXACT_INITIALIZERS_PAGE=str(dst/'state.html'))
    if warm:
        e['DERIVES_TRACE'] = '1'
    for file in files:
        (dst/file).unlink(missing_ok=True)
    with (dst/(name+'.log')).open('w') as log:
        before = time.perf_counter_ns()
        p = subprocess.Popen([dst/name,'--exact',test,'--ignored','--nocapture'],
                             cwd=work/arm/'web', stdout=log, stderr=subprocess.STDOUT, env=e)
        _, status, usage = os.wait4(p.pid,0)
        elapsed = time.perf_counter_ns()-before
        p.returncode = os.waitstatus_to_exitcode(status)
    text = (dst/(name+'.log')).read_text()
    assert p.returncode == 0 and '1 passed' in text, text[-1200:]
    if warm:
        assert ('DERIVES_CALL' in text) == (arm=='linked'), text[-1200:]
    for file in files:
        assert (dst/file).read_bytes() == (work/'stock-pages'/file).read_bytes(), (name,arm,file)
    return elapsed, int(usage.ru_maxrss)*(1 if sys.platform=='darwin' else 1024)


def main():
    for arm in ['stock','linked']:
        build(arm)
    measure()


def measure():
    meta = dict(compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'],
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                build=' '.join(cmd), cases=cases, sha256={}, results={})
    with open('publication.csv','w') as stream:
        writer = csv.writer(stream,lineterminator='\n')
        writer.writerow(['test','round','stock_ns','linked_ns','control_ns',
                         'stock_peak_bytes','linked_peak_bytes','control_peak_bytes'])
        for name, (_, files) in cases.items():
            for arm in ['stock','linked']:
                sample(arm,name,True)
            for file in files:
                meta['sha256'][file]=hashlib.sha256((work/'stock-pages'/file).read_bytes()).hexdigest()
            rows=[]
            for i in range(9):
                order=['stock','linked'] if i%2==0 else ['linked','stock']
                times={arm:sample(arm,name) for arm in order}
                a,b,c=times['stock'],times['linked'],sample('stock',name)
                writer.writerow([name,i,a[0],b[0],c[0],a[1],b[1],c[1]])
                rows.append([b[0]/a[0],c[0]/a[0],a[1],b[1]])
            meta['results'][name]=dict(zip(
                ('linked_over_stock','control_over_stock','stock_peak_bytes','linked_peak_bytes'),
                [[min(col),statistics.median(col),max(col)] for col in zip(*rows)]))
            print(name,meta['results'][name],flush=True)
    Path('publication.json').write_text(json.dumps(meta,indent=2)+'\n')


if __name__=='__main__':
    main()
