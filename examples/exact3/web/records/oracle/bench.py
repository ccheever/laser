import os, json, statistics, subprocess
from pathlib import Path

def bench(run, rust, work):
    # Compile the verbatim Rust leaf with the workspace release settings.
    source = (rust/'web/src/provenance.rs').read_text()
    start = source.index('pub(crate) fn key(')
    (work/'key.rs').write_text(source[start:source.index('\n}',start)+2])
    run(['rustc','--edition=2021','-Copt-level=3','-Cpanic=abort','-Ccodegen-units=1',
         'oracle/bench.rs','-L',work,'-lstatic=records','-o',work/'bench'],
         env=dict(os.environ,KEY_SOURCE=str(work/'key.rs'),BINDINGS=str(work/'abi/records.rs')))
    data = []
    checksum = None
    for i in range(10):
        pair = {}
        for tag in (['rust','k'] if i%2 else ['k','rust']):
            # wait4 reports the sample's own maxrss, independent of the compiler.
            with (work/'sample').open('w') as f:
                p = subprocess.Popen([work/'bench',tag], stdout=f)
                _, status, usage = os.wait4(p.pid,0)
                p.returncode = status
                assert not status
            ns, value, hwm = (work/'sample').read_text().split()
            if checksum is None: checksum = value
            assert value==checksum
            pair[tag] = dict(ns=int(ns),rss=int(hwm) or usage.ru_maxrss)
        data.append(pair)
        print(pair)
    result = dict(workload='500000 publication keys', host=os.uname().sysname,
                  rss_units='bytes' if os.uname().sysname=='Darwin' else 'KiB',
                  rss_source='VmHWM' if int(hwm) else 'wait4', checksum=checksum, warmup=data[0], pairs=data[1:])
    Path('bench.json').write_text(json.dumps(result,indent=2)+'\n')
