"""Optional reachability audit after ./check.sh. Never link the probe into the gate."""
import os
from pathlib import Path
import re
import shlex
import struct
import subprocess

root = Path(__file__).resolve().parents[1]
gate = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'warning_layout/gate'
abi = gate / 'abi'
work = gate / 'reach'
work.mkdir(exist_ok=True)
names = set()
for file in root.glob('*.lsrk'):
    names.update(re.findall(r'^(?:pub )?fn (\w+)\(', file.read_text(), re.M))


def mark(match):
    if match[1] not in names:
        return match[0]
    return match[0] + ' static int hit; if (!hit) { hit=1; puts("' + match[1] + '"); }'


# Instrument only a disposable copy. The uninstrumented release library
# and all parity comparisons are independent of this diagnostic.
body = re.sub(r'^(?:static )?uint32_t laser_(\w+)\(.*\) \{', mark,
              (abi / 'layout.c').read_text(), flags=re.M)
driver = r'''
int main(void) {
    uint32_t header[2], n;
    uint8_t out[16384];
    while (fread(header, sizeof header, 1, stdin)) {
        uint8_t *d = malloc(header[1]);
        if (!d || fread(d, 1, header[1], stdin) != header[1]) return 1;
        uint32_t status = laser_cl_warnings_layout((LaserSliceU8){d, header[1]},
            header[0], (LaserMutSliceU8){out, sizeof out}, &n);
        free(d);
        if (status || n > sizeof out) return 2;
    }
    return ferror(stdin);
}
'''
(work / 'probe.c').write_text('#include <stdio.h>\n#include <stdlib.h>\n' + body + driver)
subprocess.run(shlex.split(os.environ.get('CC', 'cc')) +
               ['-std=c11', '-O0', '-ffp-contract=off', '-I', abi, 'probe.c',
                abi / 'types.c', '-lm', '-o', 'probe'], cwd=work, check=True)
with (work / 'cases').open('w+b') as cases:
    for line in (root / 'oracle/vectors.tsv').read_text().splitlines():
        op, data, _ = line.split('\t')
        cases.write(struct.pack('=II', int(op), len(data) // 2))
        cases.write(bytes.fromhex(data))
    cases.seek(0)
    hits = subprocess.check_output([work / 'probe'], stdin=cases, cwd=work, text=True)
(work / 'hits').write_text(hits)
seen = set(hits.splitlines())
print(len(seen), 'of', len(names), 'layout functions reached')
if seen != names:
    raise SystemExit('Missing functions: ' + ', '.join(sorted(names-seen)))
