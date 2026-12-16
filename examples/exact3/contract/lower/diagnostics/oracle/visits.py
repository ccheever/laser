"""Count entries in a scratch copy of emitted C while replaying the vectors."""
import os
import re
import shlex
import struct


def verify(group, work, raw, run):
    names = sorted(name for path in group.glob('*.lsrk')
                   for name in re.findall(r'(?m)^(?:pub )?fn (\w+)\(', path.read_text()))
    code = (work / 'abi/diagnostics.c').read_text()
    counters = 'static unsigned long long cd_calls[' + str(len(names)) + '];\n'

    def instrument(m):
        return m[0] + f'\n    cd_calls[{names.index(m[1])}]++;' if m[1] in names else m[0]

    code = re.sub(r'(?m)^(?:static )?uint32_t laser_(cl_\w+)\([^\n]*\) \{', instrument, code)
    assert code.count('cd_calls[') == len(names)
    driver = r'''
#include <stdio.h>
#include <string.h>
int main(void) {
    FILE *f = fopen("visits.bin", "rb");
    uint32_t hdr[3], size;
    uint8_t input[1<<20], expected[16384], reply[16384];
    if (!f) return 1;
    while (fread(hdr, sizeof hdr, 1, f)) {
        if (hdr[1] > sizeof input || hdr[2] > sizeof expected ||
            fread(input, 1, hdr[1], f) != hdr[1] ||
            fread(expected, 1, hdr[2], f) != hdr[2]) return 2;
        if (laser_cl_diagnostics(hdr[0], (LaserSliceU8){input,hdr[1]},
                (LaserMutSliceU8){reply,sizeof reply}, &size) ||
            size != hdr[2] || memcmp(expected, reply, size)) return 3;
    }
    if (ferror(f)) return 4;
    fclose(f);
    for (size_t i = 0; i < sizeof cd_calls / sizeof *cd_calls; i++)
        printf("%llu\n", cd_calls[i]);
    return 0;
}
'''
    (work / 'visits.c').write_text(counters + code + driver)
    with (work / 'visits.bin').open('wb') as f:
        for line in raw.splitlines():
            op, data, reply = line.split('\t')
            data = bytes.fromhex(data)
            reply = bytes.fromhex(reply) if reply != '-' else b''
            f.write(struct.pack('<III', int(op), len(data), len(reply)))
            f.write(data)
            f.write(reply)
    run('visits-build', shlex.split(os.environ.get('CLANG', 'clang')) +
        ['-std=c11', '-O0', '-ffp-contract=off', '-Iabi', 'visits.c',
         'abi/types.c', '-lm', '-o', 'visits'])
    counts = list(map(int, run('visits', ['./visits']).splitlines()))
    assert len(counts) == len(names)
    hits = dict(zip(names, counts))
    assert hits['cl_diagnostics'] == len(raw.splitlines())
    assert all(counts), [name for name, count in hits.items() if not count]
    print('K functions reached', len(hits), flush=True)
    return hits
