"""Fast Lean + native check in a kmutate copy, with frozen Rust answers."""
import csv
import gzip
import os
from pathlib import Path
import re
import struct
import subprocess as sp
import tempfile
import guards


def entries():
    with open('coverage.csv') as f:
        return [r['rust_path'].split('::')[-1]+('f' if 'f32::' in r['rust_path'] else '')
                for r in csv.DictReader(f)]


def pack(folder):
    records = bytearray()
    for i, name in enumerate(entries()):
        for line in (folder/(name+'.txt')).read_text().splitlines():
            records.extend(struct.pack('<5Q',i,*map(int,line.split())))
    return records


def freeze(folder):
    records = pack(folder)
    Path('oracle/vectors.bin.gz').write_bytes(gzip.compress(records,mtime=0))
    return len(records)//40


def check():
    src = '\n'.join(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    with tempfile.TemporaryDirectory() as path:
        d = Path(path)
        k = d/'probe.lsrk'
        k.write_text(src+'\n'+guards.tests())
        sp.run([os.environ['LASER'],'build',k,'--release','--lean','--emit-abi',d],check=True)
        header = (d/'probe.h').read_text()
        body = ['''#include "probe.h"
#include <stdio.h>
int main(void) {
    uint64_t a[5];
    size_t n=0;
    while (fread(a,sizeof a,1,stdin)) {
        ++n;
        uint64_t got;
        switch (a[0]) {''']
        for i,name in enumerate(entries()):
            params = re.search(r'laser_base_'+name+r'\(([^)]*)\)',header)[1].split(',')[:-1]
            args = [f'a[{j+1}]' for j in range(len(params))]
            if name.startswith('sincos'):
                args[1]='a[2]&1'
            width = 32 if i%2 else 64
            body.append(f'''case {i}: {{
            uint{width}_t result;
            if (laser_base_{name}({','.join(args)},&result)) return 2;
            got = result;
            break;
        }}''')
        body.append('''default: return 3;
        }
        uint64_t mask = a[0]&1 ? 0x7fffffffu : 0x7fffffffffffffffULL;
        uint64_t inf = a[0]&1 ? 0x7f800000u : 0x7ff0000000000000ULL;
        if (got!=a[4] && !((got&mask)>inf && (a[4]&mask)>inf)) {
            fprintf(stderr,"case %zu, entry %llu: %llx %llx %llx expected %llx got %llx\\n",
                    n,a[0],a[1],a[2],a[3],a[4],got);
            return 1;
        }
    }
    return n==0;
}''')
        probes = re.findall(r'uint32_t (laser_test_probe_\w+)\(', header)
        assert len(probes) == guards.tests().count('pub fn test_probe_') > 0
        checks = ['    bool ok;']
        for probe in probes:
            checks.append(f'    if ({probe}(&ok) || !ok) {{ fprintf(stderr,"{probe} failed\\n"); return 4; }}')
        body[-1] = body[-1].replace('    return n==0;', '\n'.join(checks)+'\n    return n==0;')
        c = d/'test.c'
        c.write_text('\n'.join(body))
        sp.run(['clang','-ffp-contract=off','-fno-fast-math','-O0',d/'probe.c',c,
                '-lm','-o',d/'test'],check=True)
        data = gzip.decompress(Path('oracle/vectors.bin.gz').read_bytes())
        assert len(data)%40 == 0 and data
        result = sp.run([d/'test'],input=data,timeout=10)
        if not result.returncode:
            print('Passed',len(data)//40,'frozen vectors')
        return result.returncode


if __name__ == '__main__':
    raise SystemExit(check())
