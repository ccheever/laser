"""Run the copied K with its embedded tests and the committed binary rows."""
import gzip, os, re, subprocess, sys, tempfile
from pathlib import Path

sys.dont_write_bytecode=True
route = sys.argv[1:]==['redirect']
if route:
    root=Path('vendor/core-route')
    parts=[re.sub('^(from .*|@export_abi)$','',(root/(s+'.lsrk')).read_text(),flags=re.M)
            for s in (root/'order').read_text().split()]
    parts.extend(Path(p).read_text() for p in ('redirect.lsrk','redirect_test.lsrk'))
else:
    from join import evaluator
    parts=list(evaluator())
    parts.append(Path('oracle/wire.lsrk').read_text())
    parts.append(Path('oracle/replay.lsrk').read_text().replace('fn ce_replay(', 'pub fn ce_replay('))
source='\n'.join(parts)
with tempfile.TemporaryDirectory() as tmp:
    d=Path(tmp)
    k=d/'suite.lsrk'
    k.write_text(source)
    subprocess.run([os.environ['LASER'],'build',k,'--target=native64','--dev','--lean',
                    '--emit-abi',d,'--static-lib',d/'libsuite.a'],check=True,stdout=subprocess.DEVNULL)
    tests=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',source,re.M)
    assert tests
    main=['#include "suite.h"','#include <stdio.h>', 'int main(void){bool passed=false;']
    for test in tests:
        main.append(f'if(laser_{test}(&passed)||!passed){{puts("{test}");return 1;}}')
    if not route:
        main.append("""
        static uint8_t input[16777216], dst[32768];
        uint32_t n[3], group=0;
        while (fread(n,4,3,stdin)==3) {
            group++; size_t len=(size_t)n[0]+n[1];
            if (len>sizeof(input)||n[2]>sizeof(dst)||fread(input,1,len,stdin)!=len) return 2;
            uint32_t bad=0;
            if(laser_ce_replay((LaserSliceU8){input,n[0]},(LaserSliceU8){input+n[0],n[1]},
                               (LaserMutSliceU8){dst,n[2]},&bad)||bad){printf("group %u row %u",group,bad);return 3;}
        }
        if(!feof(stdin))return 4;
        """)
    main.append('return 0;}')
    (d/'check.c').write_text('\n'.join(main))
    subprocess.run(['clang','-std=c11','-ffp-contract=off',d/'check.c',d/'libsuite.a','-lm','-o',d/'run'],check=True)
    data=b'' if route else gzip.decompress(Path('oracle/vectors.gz').read_bytes())
    try:
        sys.exit(subprocess.run([d/'run'],input=data,timeout=15).returncode)
    except subprocess.TimeoutExpired:
        sys.exit(124)
