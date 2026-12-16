"""Exercise all committed vectors and refusal cases in each kmutate copy."""
import os
import re
import shlex
import struct
import subprocess


def replay(work, here, source, raw, run):

    tests = (here / 'tests.lsrk').read_text()
    tests = tests.replace('fn cl_diagnostics_batch(', '@export_abi\npub fn cl_diagnostics_batch(')
    tests = tests.replace('pub fn test_', '@export_abi\npub fn test_')
    (work / 'probe.lsrk').write_text(source + '\n' + tests)
    run([os.environ['LASER'], 'build', 'probe.lsrk', '--dev', '--lean',
         '--emit-abi', 'abi', '--static-lib', 'probe.a'], 'compile')
    with (work / 'cases').open('wb') as f:
        for i,line in enumerate(raw.splitlines(),1):
            op, data, reply = line.split('\t')
            data = bytes.fromhex(data)
            reply = bytes.fromhex(reply) if reply != '-' else b''
            f.write(struct.pack('<IIII', int(op), i, len(data), len(reply)))
            f.write(data)
            f.write(reply)
    length = (work / 'cases').stat().st_size
    assert 0 < length < 2**32
    checks = ''.join('    if (laser_'+name+'(&ok) || !ok) return 3;\n'
                     for name in re.findall(r'pub fn (test_cl_\w+)', tests))
    (work / 'main.c').write_text('''#include "probe.h"
#include <stdio.h>
#include <stdlib.h>
int main(void) {
    const uint32_t n = '''+str(length)+''';
    uint8_t *data = malloc(n);
    bool ok = false; uint32_t mismatch = 0;
    if (!data || fread(data,1,n,stdin)!=n) return 1;
    if (laser_cl_diagnostics_batch((LaserSliceU8){data,n},&mismatch) || mismatch) return 2;
    free(data);
'''+checks+'''    return 0;
}
''')
    run(shlex.split(os.environ.get('CC', 'cc')) + ['-std=c11', '-ffp-contract=off', '-Iabi', 'main.c',
        'probe.a', '-lm', '-o', 'replay'], 'link')
    with (work / 'cases').open('rb') as cases:
        result = subprocess.run([work/'replay'], cwd=work, stdin=cases, timeout=30)
        if result.returncode: raise SystemExit(result.returncode)


if __name__=='__main__':
    from assembly import here,library
    from pathlib import Path
    root=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'cl_diagnostics'/'probe'
    work=root/os.environ.get('CD_TRIAL','trial')/Path(os.environ.get('KMUTATE_ROOT','base')).name
    work.mkdir(parents=True,exist_ok=True)
    os.environ['TMPDIR']=str(work)
    _,source=library(work)
    def run(cmd,tag):
        with (work/(tag+'.log')).open('w') as log:
            subprocess.run(cmd,cwd=work,stdout=log,stderr=subprocess.STDOUT,check=True)
    replay(work,here,source,(here/'vectors.tsv').read_text(),run)
