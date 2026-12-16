import json
import os
from pathlib import Path
import resource
import subprocess
import sys
import re
from adapter.overlay import adapter


def measure(work):
    samples = []
    for i in range(9):
        row = {}
        for lang in (['k', 'rust'] if i%2 else ['rust','k']):
            # wait4 returns this child alone, excluding the compiler and previous samples.
            p = subprocess.Popen(['./probe', lang], stdout=subprocess.PIPE, cwd=work)
            _, status, usage = os.wait4(p.pid, 0)
            p.returncode = os.waitstatus_to_exitcode(status)
            assert p.returncode == 0
            ns, checksum = map(int, p.stdout.read().split())
            row[lang] = dict(ns=ns, rss_bytes=int(usage.ru_maxrss)*(1 if sys.platform=='darwin' else 1024))
            row.setdefault('checksum', checksum)
            assert row['checksum'] == checksum
        print(row)
        samples.append(row)
    (work/'samples.json').write_text(json.dumps(samples,indent=2)+'\n')


def probes(work, flags, bench):
    (work/'adapter.rs').write_text(adapter())
    (work/'probe.rs').write_bytes(Path('oracle/probe.rs').read_bytes())
    binding = (work/'abi/integration.rs').read_text()
    command = [*flags, '-Lnative=.', 'probe.rs', '-o', 'probe']
    env = dict(os.environ, GC_ROOT_ABI=str(work/'abi/integration.rs'))
    subprocess.run(command, cwd=work, env=env, check=True)
    if bench:
        measure(work)
        return
    cases, tick, player = map(int,subprocess.check_output(['./probe'], cwd=work).split())
    assert cases>=1000000 and min(tick,player)>0
    return dict(per_decoder=cases, tick_end=tick, player_end=player)


def omissions(work, flags):
    # Mark the generated binding only after its C status check succeeds.
    binding = (work/'abi/integration.rs').read_text()
    entries = sorted(set(re.findall(r'\bgc_(?:data|integration)_\w+',adapter())))
    exported = [name for file in ('numbers.lsrk','debug.lsrk')
                for name in re.findall(r'^pub fn (gc_\w+)\(', Path(file).read_text(), re.M)]
    assert entries == sorted(exported)
    def trace(m):
        if m[1] not in entries:
            return m[0]
        return m[0] + f'\n    println!("{m[1]}");'
    tracked = re.sub(r'let st = unsafe \{ laser_(gc_\w+)\(.*?\) \};\s*LaserError::from_status\(st\)\?;', trace, binding)
    (work/'tracked.rs').write_text(tracked)
    (work/'omissions.rs').write_bytes(Path('oracle/adapter/omissions.rs').read_bytes())
    subprocess.run([*flags, '-Lnative=.', 'omissions.rs'], cwd=work, check=True,
                   env=dict(os.environ,GC_ROOT_ABI=str(work/'tracked.rs')))
    def observe(skip):
        hits = subprocess.check_output(['./omissions',skip],cwd=work,text=True).splitlines()
        return set(entries) - set(hits)
    assert entries and not observe('')
    refused = []
    for entry in entries:
        assert observe(entry) == {entry}, entry
        refused.append(entry)
    return refused
