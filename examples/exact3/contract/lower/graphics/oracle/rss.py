"""After check.sh bench, run each arm in a separate copy of the same process."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'graphics'
driver = (work / 'driver.rs').read_text()
# Keep the driver, words and linker inputs identical. A runtime selection
# leaves both implementations in the binary but touches just one per run.
start = driver.index('        for round in 0..6')
end = driver.index('                let start = Instant::now();', start)
tail = driver.index('                times[arm] =', end)
source = driver[:start] + '''
        let arm: usize = std::env::args().nth(1).unwrap().parse().unwrap();
        let mut sums = [0; 2];
''' + driver[end:tail] + '''
        println!("{} {}", sums[arm], start.elapsed().as_nanos());
    }
}
'''
(work / 'memory.rs').write_text(source)
subprocess.run(['rustc', '--edition=2024', '-O', '--cfg', 'bench', 'memory.rs',
                '-L', '.', '-l', 'static=graphics'], cwd=work, check=True)
mac = sys.platform == 'darwin'
flags = ['-l'] if mac else ['-f', '%M maximum resident set size']
timer = shutil.which('time')
rows = ['pair\trust_bytes\tk_bytes\thits']
for i in range(6):
    rss = [0, 0]
    hits = [0, 0]
    for arm in (i % 2, 1 - i % 2):
        p = subprocess.run([timer, *flags, './memory', str(arm)], cwd=work,
                           text=True, capture_output=True, check=True)
        hits[arm] = int(p.stdout.split()[0])
        size = re.search(r'(\d+)\s+maximum resident set size', p.stderr)
        rss[arm] = int(size[1]) * (1 if mac else 1024)
    assert hits[0] == hits[1] and hits[0] > 0
    rows.append(f'{i+1}\t{rss[0]}\t{rss[1]}\t{hits[0]}')
report = '\n'.join(rows) + '\n'
(work / 'rss.tsv').write_text(report)
print(report, end='')
