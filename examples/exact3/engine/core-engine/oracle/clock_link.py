"""Select the state group's actual clock readers for standalone sibling calls."""
from pathlib import Path


def source():
    code = Path('state/clock_arm.lsrk').read_text()
    clamp = code[:code.index('const CE_STATE_PLAIN:')]
    begin = code.index('// request = last serial')
    end = code.index('// Select a lease', begin)
    return clamp + code[begin:end]


if __name__ == '__main__':
    import sys
    Path(sys.argv[1], 'clock_reads.lsrk').write_text(source())


def drive():
    code = Path('engine/clock.lsrk').read_text()
    start = code.index('fn ce_clock_next(')
    return code[start:code.index('\n\n', start)] + '\n'
