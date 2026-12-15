"""Run inside each kmutate copy. Use its K, not a prebuilt library."""
import gzip
import os
from pathlib import Path
import re
import subprocess
import tempfile

os.environ['LOC_SWEEP'] = '1'
with tempfile.TemporaryDirectory() as directory:
    out = Path(directory)
    source = out/'location.lsrk'
    parts = [Path(m+'.lsrk').read_text().expandtabs(2) for m in Path('modules').read_text().splitlines()]
    source.write_text('\n'.join(parts)+'\n'+Path('oracle/replay.lsrk').read_text()
                      +'\n'+Path('oracle/sweep-guards.lsrk').read_text())
    log = subprocess.check_output([os.environ['LASER'], 'build', source, '--target=native64',
                                   '--dev', '--lean', '--emit-abi', out], text=True)
    obj = Path(re.search(r'^  obj: (.+)$', log, re.M)[1])
    tests = re.findall(r'uint32_t (laser_test_\w+)\(bool \*out_ret\);', (out/'location.h').read_text())
    if not tests:
        raise ValueError('no K tests')
    code = '#define main replay_main\n#include "replay.c"\n#undef main\nint main(int argc, char **argv) { bool ok;\n'
    for test in tests:
        code += f'if ({test}(&ok) || !ok) {{ puts("{test}"); return 1; }}\n'
    (out/'suite.c').write_text(code+'return replay_main(argc,argv); }\n')
    (out/'vectors.bin').write_bytes(gzip.decompress(Path('oracle/mutation-vectors.gz').read_bytes()))
    subprocess.run(['clang','-std=c11','-O1','-ffp-contract=off','-Ioracle','-I',out,
                    out/'suite.c',obj,'-o',out/'test'], check=True)
    subprocess.run([out/'test',out/'vectors.bin'], check=True, timeout=15)
