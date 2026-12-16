"""Extra kmutate check for the test fixture. Run from a copy of core-plan."""
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile

from corpus import inputs
from frames import batches, encode, suite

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
    # Refuse widths that cannot fit a complete binary tree before allocating.
    for width in [2**30 + 1, 2**32 - 1]:
        yield struct.pack('<I', width), 1


def program():
    _, _, queries = inputs()
    short = [row for row in queries if row[1][0] <= 1024]
    code = imported_owner(join()) + suite(batches(short))
    for i, (block, expected) in enumerate(checks(short)):
        data = ''.join(f'\\x{x:02x}' for x in block)
        code += f'\n@export_abi\npub fn test_cp_window_cases_bad_{i}() -> u32:\n\tfacets no_gc, fuel\n'
        code += f'\tif cp_window_cases_replay(b"{data}")=={expected}: return 0\n\treturn 1\n'
    return code


def main():
    assert Path.cwd().resolve() == PORT
    if 'KMUTATE_ROOT' in os.environ:
        assert Path(os.environ['KMUTATE_ROOT']).resolve() == PORT
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        path = 'verify_fixture.lsrk'
        shutil.copyfile('types.lsrk', Path(tmp) / 'types.lsrk')
        (Path(tmp) / path).write_text(program())
        proc = subprocess.run([os.environ['LASER'], 'test', path, '--json', '--pilot-fuel',
                               '200000000', '--native-timeout-ms', '3600000'],
                              cwd=tmp, text=True, stdout=subprocess.PIPE)
        passed, total = parity_report.counts(proc.stdout, proc.returncode, tmp, path)
        print(f'{passed}/{total} passed')
        return proc.returncode


if __name__ == '__main__':
    sys.exit(main())
