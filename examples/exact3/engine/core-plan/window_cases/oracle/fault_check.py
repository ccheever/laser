"""Comparator self-tests and fixed-vector mutation checks. Run from a copy of core-plan."""
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

from corpus import inputs
from frames import batches, encode, keyed, suite

PORT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(PORT / 'oracle'))
import parity_report
from schema import imported_owner
from trace import join


def checks(queries):
    # The driver is also the comparator. Deliberately corrupt each family
    # of expected answers and require the precise field and ordinal.
    case = next(row for row in queries if row[1][0] <= 64 and len(row[2]) >= 8)
    block, = batches([case])
    _, frame = encode(*case[1:])
    assert block.endswith(frame) and struct.unpack_from('<I', block, 40)[0] == 1
    base = bytearray(block)
    struct.pack_into('<I', base, 40, 2)
    for offset, code in [(48, 1), (56, 2), (64, 3), (68, 4), (76, 5),
                         (84, 6), (92, 7), (100, 9), (108, 9)]:
        bad = bytearray(frame)
        bad[offset] ^= 1
        yield base + bad, 20 + code
    # A damaged fixture can contain two finite leaves whose sum overflows.
    # A wide rebuild must reject it even with no geometry requests.
    header = struct.pack('<IIIQQQII', 2, 0, 2, 0, 0, 0, 1, 0)
    yield header + struct.pack('<IIQB', 0, 2, 0x7fefffffffffffff, 1), 3
    # The same overflow via two narrow edits must refuse during update.
    header = struct.pack('<IIIQQQII', 64, 0, 2, 0, 0, 0, 2, 0)
    yield header + b''.join(struct.pack('<IIQB', i, i+1, 0x7fefffffffffffff, 1)
                            for i in range(2)), 2
    # Refuse widths that cannot fit a complete binary tree before allocating.
    for width in [2**30 + 1, 2**32 - 1]:
        yield struct.pack('<I', width), 1

    # Invalid key count, estimate, duplicate key and gap.
    inf = 0x7ff0000000000000
    yield struct.pack('<IQQI', 0, 0, 0, 9), 4
    yield struct.pack('<IQQI', 0, inf, 0, 0), 5
    yield struct.pack('<IQQIII', 0, 0, 0, 2, 0, 0), 6
    yield struct.pack('<IQQI', 0, 0, inf, 0), 7


def program(fast=False):
    _, _, queries = inputs()
    short = [row for row in queries if row[1][0] <= 1024]
    blocks = batches(short)
    pins = [block for block, _, _ in keyed()]
    if fast:
        blocks = blocks[:5]
        pins = pins[3:4]
    code = imported_owner(join()) + suite(blocks + pins)
    for i, (block, expected) in enumerate(checks(short)):
        data = ''.join(f'\\x{x:02x}' for x in block)
        code += f'\n@export_abi\npub fn test_cp_window_cases_bad_{i}() -> u32:\n\tfacets no_gc, fuel\n'
        code += f'\tif cp_window_cases_replay(b"{data}")=={expected}: return 0\n\treturn 1\n'
    return code


def main():
    assert Path.cwd().resolve() == PORT
    if 'KMUTATE_ROOT' in os.environ:
        assert Path(os.environ['KMUTATE_ROOT']).resolve() == PORT
    if sys.argv[1:] not in ([], ['--fast']):
        raise SystemExit('usage: fault_check.py [--fast]')
    Path(os.environ['CARGO_TARGET_DIR']).mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        path = 'verify_fixture.lsrk'
        shutil.copyfile('types.lsrk', Path(tmp) / 'types.lsrk')
        (Path(tmp) / path).write_text(program('--fast' in sys.argv))
        proc = subprocess.run([os.environ['LASER'], 'test', path, '--json', '--pilot-fuel',
                               '200000000', '--native-timeout-ms', '3600000'],
                              cwd=tmp, text=True, stdout=subprocess.PIPE)
        passed, total = parity_report.counts(proc.stdout, proc.returncode, tmp, path)
        print(f'{passed}/{total} passed')
        return proc.returncode


if __name__ == '__main__':
    sys.exit(main())
