#!/usr/bin/env python3
"""[observed] Interleaved whole-family ReplayProfile measurements and substitution."""
import json
import sys
from pathlib import Path
from run import run

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = ROOT/'raw/ck1l'
PROFILER = '../showcase/checking/ReplayProfile.lean'
LOCAL = ['CheckCostLayout.FrozenForms', 'CheckCostLayout.Parameterized',
         'CheckCostLayout.Blocks'] + [f'CheckCostLayout.Blocks{i:02d}' for i in range(30)]
PARTITION = ['CheckCostLayout.'+n for n in ['Indexed', 'BlocksTable', 'OrderTable',
             'PositionsTable', 'PartitionBridge', 'PartitionProofs', 'Partitions']]


def prepare():
    pairs = dict(line.split('\t') for line in (RAW/'statement-pairs.tsv').read_text().splitlines())
    assert len(pairs) == 1927
    old_local = [a for a,b in pairs.items() if b.startswith('CheckCostLayout.Blocks.')]
    old_partition = sorted(set(pairs)-set(old_local))
    assert len(old_local) == 1912 and len(old_partition) == 15
    for family, names, modules in [('local', old_local, LOCAL),
                                    ('partition', old_partition, PARTITION)]:
        (RAW/f'{family}-original.selection').write_text(''.join('decl '+n+'\n' for n in sorted(names)))
        (RAW/f'{family}-replacement.selection').write_text(''.join('module '+m+'\n' for m in modules))
    selected = [line[5:] for line in (ROOT/'showcase/checking/layout-image.selection').read_text().splitlines()
                if line.startswith('decl ')]
    assert len(selected) == 2061 and set(pairs) <= set(selected)
    untouched = sorted(set(selected)-set(pairs))
    assert len(untouched) == 134
    (RAW/'substitution.selection').write_text(''.join('decl '+n+'\n' for n in untouched)+
                                            'prefix CheckCostLayout\n')
    (RAW/'coverage.json').write_text(json.dumps({'original_local':old_local,
        'original_partition':old_partition, 'untouched':untouched,
        'replacement_local_modules':LOCAL,'replacement_partition_modules':PARTITION}, indent=2)+'\n')


def measure(tag, selection):
    meta = run(tag, ['lake', 'env', 'lean', '--run', PROFILER, 'CheckCostLayout',
                     'select:../raw/ck1l/'+selection+'.selection', '../raw/ck1l/'+tag+'.tsv'])
    with (PACKAGE/'CK1L.md').open('a') as out:
        out.write(f"\n[observed] Completed `{tag}`: {meta['checked_units']} units, "
                  f"{meta['kernel_s']:.6f} kernel s, {meta['peak_tree_gb']:.3f} GB sampled tree peak. "
                  f"Start: {meta['start']['uptime']}. Full concurrent state in `{tag}.json`.\n")


if __name__ == '__main__':
    prepare()
    if sys.argv[1:] == ['--prepare']:
        pass
    elif sys.argv[1:] == ['--deps']:
        run('deps', ['lake','env','lean','--run',PROFILER,'CheckCostLayout','deps','../raw/ck1l/deps.tsv'])
    elif sys.argv[1:] == ['--substitution']:
        measure('substitution', 'substitution')
    elif len(sys.argv) == 3:
        measure(sys.argv[1], sys.argv[2])
    else:
        for repetition in range(1,4):
            families = ['local', 'partition'] if repetition != 2 else ['partition', 'local']
            variants = ['original', 'replacement'] if repetition != 2 else ['replacement', 'original']
            for family in families:
                for variant in variants:
                    measure(f'{family}-{variant}-{repetition}', f'{family}-{variant}')
