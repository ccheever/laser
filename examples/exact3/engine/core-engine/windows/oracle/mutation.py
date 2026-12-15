"""Rebuild a focused replay in the isolated kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import replay
from check import wake_cases

name = sys.argv[1]
tests = replay.generate()
parts = tests.split('@export_abi')
helpers = parts[0]
decoder, registry = helpers.split('fn ce_windows_registry_case')
registry = 'fn ce_windows_registry_case'+registry
focused = {
    'wake': ([], '', (), wake_cases()),
    'registry': (['vendor/base/text','wake','snapshot'], registry, ('registry','refusals'), ''),
    'snapshot': (['vendor/base/text'], decoder, ('decode','encode','prefixes'), ''),
    'digest': (['vendor/base/checksum'], '', ('digest',), ''),
}
deps, prefix, names, tail = focused[name]
src = '\n'.join(Path(f+'.lsrk').read_text() for f in deps+[name])
for test in parts[1:]:
    if any('fn test_ce_windows_'+n in test for n in names):
        tail+='@export_abi'+test
with tempfile.TemporaryDirectory() as temp:
    path=Path(temp)/'mutant.lsrk'
    path.write_text(src+'\n'+prefix+'\n'+tail)
    sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
