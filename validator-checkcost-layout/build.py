#!/usr/bin/env python3
"""[observed] Compile only explicitly named own modules, serially; never Lake build."""
import sys
from pathlib import Path
from run import RAW, run

PACKAGE = Path(__file__).resolve().parent


def build(module):
    assert module.startswith('CheckCostLayout')
    source = Path(module.replace('.', '/') + '.lean')
    output = Path('.lake/build/lib/lean') / source.with_suffix('.olean')
    (PACKAGE/output).parent.mkdir(parents=True, exist_ok=True)
    tag = 'build-'+module
    attempt = 1
    while (RAW/(tag+'.json')).exists():
        attempt += 1
        tag = 'build-'+module+'-'+str(attempt)
    run(tag, ['lake', 'env', 'lean', '-o', str(output), str(source)])


if __name__ == '__main__':
    for module in sys.argv[1:]:
        build(module)
