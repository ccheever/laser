"""Lend the existing Saves header and identity functions to a sibling provider."""
from pathlib import Path
import sys


def source(core):
    head = (core/'saves/head.lsrk').read_text()
    routes = (core/'saves/routes.lsrk').read_text()
    head = head[:head.index('// Validate host counts')].replace('record GcSavesHead:', 'pub record GcSavesHead:')
    routes = routes[:routes.index('record GcSavesRoute:')]
    return (head + routes).replace('@export_abi\n', '')


if __name__ == '__main__':
    Path('load_routes.lsrk').write_text(source(Path(sys.argv[1])))
