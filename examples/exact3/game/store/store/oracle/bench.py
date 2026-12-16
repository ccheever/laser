from pathlib import Path
import hashlib
import json
import os
import platform
import re
import statistics
import subprocess
import sys


def measure(here, work, pin):
    work.mkdir(exist_ok=True, parents=True)
    commands = []
    def execute(*args):
        commands.append(' '.join(map(str, args)).replace(str(work), '$WORK')
                        .replace(str(here), '.').replace(os.environ['LASER'], '$LASER'))
        return subprocess.check_output(args, text=True, stderr=subprocess.STDOUT)

    source = work/'hot.lsrk'
    body = '\n'.join((here/p).read_text() for p in
                     ('../types.lsrk','../base/page/table.lsrk','change.lsrk','column.lsrk'))
    source.write_text(body)
    result = json.loads(execute(os.environ['LASER'], 'build', source, '--release','--lean',
                   '--emit-abi', work, '--static-lib', work/'libhot.a', '--json'))
    assert result['ok']
    os.environ['STORE_MARK_ABI'] = str(work/'hot.rs')
    exe = work/'sample'
    execute('rustc', '--edition=2021', '-O', '-Coverflow-checks=yes', '-Ccodegen-units=1',
            here/'oracle/bench.rs', '-L', work, '-lstatic=hot', '-o', exe)
    raw = execute(exe)
    print('rust_ns,k_ns,control_ns,checksum\n'+raw)
    pairs = [list(map(int, row.split(','))) for row in raw.splitlines()]
    assert len(pairs)==11 and len({v[3] for v in pairs})==1
    rss = {}
    for mode in ('rust','k'):
        if sys.platform == 'darwin':
            raw = execute('/usr/bin/time','-l',exe,mode)
            rss[mode] = int(re.search(r'(\d+)\s+maximum resident set size', raw)[1])
        else:
            raw = execute('/usr/bin/time','-f','peak_kib=%M',exe,mode)
            rss[mode] = int(re.search(r'peak_kib=(\d+)', raw)[1])*1024
    median = statistics.median
    change = lambda i: round(100*median(p[i]/p[0]-1 for p in pairs),2)
    report = dict(workload='One million seeded hot row stamps on a private 512-row page',
                  order='K first on even rounds, two warmups, Rust repeat last',
                  columns=['rust_ns','k_ns','control_ns','checksum'], samples=pairs,
                  paired_percent=change(1), control_percent=change(2), peak_rss_bytes=rss,
                  compiler_pin=pin, rust_pin=os.environ['EXACT3_PIN'], host=platform.platform(),
                  rustc=execute('rustc','--version').strip(), commands=commands,
                  k_sha256=hashlib.sha256(body.encode()).hexdigest())
    print(report['paired_percent'],report['control_percent'],rss)
    (here/'bench.json').write_text(json.dumps(report,indent=2)+'\n')
