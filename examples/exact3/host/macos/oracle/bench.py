from pathlib import Path
import os
import platform
import re
import json
import subprocess


def bench(run, rust, work, measure):
    src = (rust / 'host/macos/src/lib.rs').read_text()
    method = src.split('    pub fn executable_name(')[1].split('\n    }', 1)[0]
    (work / 'stock.rs').write_text('struct MacosAppConfig { name: String }\n'
                                  'impl MacosAppConfig { pub fn executable_name(' + method + '\n    }\n}\n')
    for f in ('bench.rs', 'names.rs'):
        (work / f).write_bytes(Path('oracle', f).read_bytes())
    run('rustc', '--edition=2021', '-O', 'bench.rs', '-Lnative=.', '-lstatic=mac')
    root = rust / 'host/macos'
    checked = int(run('./bench', root, 'verify'))
    if not measure:
        return checked
    samples = []
    for i in range(6):
        for lang in (['K', 'Rust'] if i % 2 else ['Rust', 'K']):
            darwin = platform.system() == 'Darwin'
            timing = ['/usr/bin/time', '-l'] if darwin else ['/usr/bin/time', '-f', '%M maximum resident set size']
            proc = subprocess.run(timing + ['./bench', root, lang], cwd=work, capture_output=True,
                                  check=True, text=True)
            count, size, ns = map(int, proc.stdout.split())
            rss = int(re.search(r'(\d+)\s+maximum resident set size', proc.stderr)[1])
            row = dict(pair=i, language=lang, calls=count, output_bytes=size, elapsed_ns=ns,
                       peak_rss_bytes=rss if darwin else 1024 * rss)
            print(row, flush=True)
            samples.append(row)
    assert len(set((s['calls'], s['output_bytes']) for s in samples)) == 1
    Path('bench.json').write_text(json.dumps(dict(workload='executable_name', host=platform.platform(),
        compiler=os.environ['LASER_PIN'], rustc=run('rustc','--version').strip(), samples=samples), indent=2)+'\n')
