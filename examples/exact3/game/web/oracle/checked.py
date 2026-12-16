"""Checked native alternative for high-volume independent fault sweeps."""
from pathlib import Path
import os, re, subprocess

def compare(source):
    tests=re.findall(r'^pub fn (test_\w+)\(',source,re.M)
    assert tests
    # Export every selected assertion. The same vector bodies also run in
    # laser test (three arms) and the Wasm suite in the main check.
    contracts=all('pub fn gw_'+n+'(' in source for n in ('enqueue','drive','prepare','suffix'))
    if contracts:
        source=re.sub(r'^pub fn gw_(enqueue|prepare|drive|suffix)\(',r'@export_abi\n\g<0>',source,flags=re.M)
    Path('fault.lsrk').write_text(source.replace('pub fn test_', '@export_abi\npub fn test_'))
    subprocess.run([os.environ['LASER'],'build','fault.lsrk','--dev','--lean',
                    '--emit-abi','abi','--static-lib','libfault.a'],check=True)
    calls=''.join('    if(laser_'+name+'(&ok) || !ok) return 1;\n' for name in tests)
    Path('runner.c').write_text('#include "abi/fault.h"\nint main(void){bool ok;\n'+calls+'    return 0;\n}\n')
    subprocess.run(['clang','-O0','-std=c11','-ffp-contract=off','runner.c',
                    'libfault.a','-lm','-o','run'],check=True)
    subprocess.run(['./run'],check=True)
    if contracts:
        Path('contract.c').write_text(Path('oracle/contract.c').read_text().replace('abi/web.h','abi/fault.h'))
        subprocess.run(['clang','-O0','-std=c11','contract.c','libfault.a','-lm','-o','contract'],check=True)
        subprocess.run(['./contract'],check=True)
