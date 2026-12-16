"""Lend the existing Saves step selection to the typed path owner."""
from pathlib import Path
import sys


def source(core):
    text = (core/'saves/plan.lsrk').read_text()
    return text[:text.index('// Preparation actions.')].replace('@export_abi\n', '').replace(
        'record GcSavesPlan:', 'pub record GcSavesPlan:')


if __name__ == '__main__':
    Path('plan_ops.lsrk').write_text(source(Path(sys.argv[1])))
