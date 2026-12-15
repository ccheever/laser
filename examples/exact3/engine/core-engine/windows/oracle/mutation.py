"""Rebuild a focused replay in the isolated kmutate copy."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile
import replay
from check import wake_cases
from build import join

def focused(name):
    tests = replay.generate()
    parts = tests.split('@export_abi')
    decoder, registry = parts[0].split('fn ce_windows_registry_case')
    registry = 'fn ce_windows_registry_case'+registry
    engine = (['vendor/base/text'], 'const CE_NAV_SNAPSHOT_SCHEMA: u32=1\n',
              ('private_actions','text_handoff','delegation','restore','fold','sync','modal'), '')
    groups = {
        'wake': ([], '', (), wake_cases()),
        'registry': (['vendor/base/text','wake','snapshot'], registry, ('registry','refusals','reserve','exact_capacity'), ''),
        'snapshot': (['vendor/base/text'], decoder, ('decode','encode','prefixes'), ''),
        'digest': (['vendor/base/checksum'], '', ('digest',), ''),
        'wide': (['vendor/base/text','vendor/base/checksum','wake','snapshot','registry','digest'], '', ('wide_',), ''),
        'effects': (['vendor/base/text','wake','window'], 'const CE_NAV_SNAPSHOT_SCHEMA: u32=1\n', ('effect_',), ''),
        'bounds':engine,'window':engine,
    }
    deps, prefix, names, tail = groups[name]
    if name in ('bounds','window'):
        deps+=['window' if name=='bounds' else 'bounds']
    for test in parts[1:]:
        if any('fn test_ce_windows_'+n in test for n in names):
            tail+='@export_abi'+test
    return join(deps+[name])+'\n'+prefix+'\n'+tail

if __name__=='__main__':
    # A mutated binary-search guard can spin forever in both native arms.
    # Bound each child independently. The unchanged replay must pass first.
    import resource
    if os.environ.get('KMUTATE_ROOT'):
        resource.setrlimit(resource.RLIMIT_CPU, (25, 30))
    with tempfile.TemporaryDirectory() as temp:
        path=Path(temp)/'mutant.lsrk'
        path.write_text(focused(sys.argv[1]))
        sys.exit(subprocess.call([os.environ['LASER'],'test',path]))
