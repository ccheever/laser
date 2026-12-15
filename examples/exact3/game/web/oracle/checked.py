"""Checked native alternative for high-volume independent fault sweeps."""
from pathlib import Path
import os, re, subprocess

def compare(source):
    tests=re.findall(r'^pub fn (test_\w+)\(',source,re.M)
    assert tests
    # Export every selected assertion. The same vector bodies also run in
    # laser test (three arms) and the Wasm suite in the main check.
    Path('fault.lsrk').write_text(source.replace('pub fn test_', '@export_abi\npub fn test_'))
    subprocess.run([os.environ['LASER'],'build','fault.lsrk','--dev','--lean',
                    '--emit-abi','abi','--static-lib','libfault.a'],check=True)
    calls=''.join('    if(laser_'+name+'(&ok) || !ok) return 1;\n' for name in tests)
    Path('runner.c').write_text('#include "abi/fault.h"\nint main(void){bool ok;\n'+calls+'    return 0;\n}\n')
    subprocess.run(['clang','-O0','-std=c11','-ffp-contract=off','runner.c',
                    'libfault.a','-lm','-o','run'],check=True)
    subprocess.run(['./run'],check=True)
