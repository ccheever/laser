"""Compare the pinned stateless Session::advance with the borrowed K clock."""
import json
import os
from pathlib import Path
import platform
import re
import shutil
import statistics
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path('../oracle').resolve()))
from pins import pins

rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
target.mkdir(parents=True, exist_ok=True)
report = pins(rust, laser)


def sample(work, arm):
    darwin = platform.system() == 'Darwin'
    timing = ['-l'] if darwin else ['-f', '%M']
    out = subprocess.run(['/usr/bin/time', *timing, './bench', arm], cwd=work,
                         text=True, capture_output=True, check=True)
    ns, digest = map(int, out.stdout.split())
    rss = int(re.search(r'(\d+)\s+maximum resident set size', out.stderr)[1]) if darwin else int(out.stderr)*1024
    return dict(ns=ns, checksum=digest, peak_bytes=rss)


with tempfile.TemporaryDirectory(dir=target) as directory:
    work = Path(directory)
    os.environ['TMPDIR'] = directory
    source = (rust / 'engine/core-plan/src/state.rs').read_text()
    maximum, = re.findall('^pub const MAX_CLOCK: .*', source, re.M)
    at = source.index('    pub fn advance(')
    method = source[at:source.index('\n    }', at) + 6]
    (work / 'advance.rs').write_text(maximum + '\nimpl Session {\n' + method + '\n}\n')
    shutil.copyfile('oracle/bench.rs', work / 'bench.rs')
    shutil.copyfile('../session/clock.lsrk', work / 'clock.lsrk')
    subprocess.run([laser, 'build', 'clock.lsrk', '--release', '--lean', '--emit-abi', 'abi',
                    '--static-lib', 'abi/libclock.a'], cwd=work, check=True)
    subprocess.run(['rustc', '--edition=2024', '-Copt-level=3', 'bench.rs', '-L', 'abi',
                    '-lstatic=clock', '-o', 'bench'], cwd=work, check=True)
    pairs = []
    for i in range(10):
        order = ['k','rust'] if i%2 else ['rust','k']
        pair = {arm: sample(work, arm) for arm in order}
        assert pair['rust']['checksum'] == pair['k']['checksum']
        if i:
            print(i, pair, flush=True)
            pairs.append(pair)
    report.update(workload='stateless Session::advance', calls=700000, pairs=pairs,
                  median_ratio=statistics.median(p['k']['ns']/p['rust']['ns'] for p in pairs))
    Path('baseline.json').write_text(json.dumps(report, indent=2)+'\n')
