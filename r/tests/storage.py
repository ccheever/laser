"""Run the same storage protocol with a temporary file and in a law. LLP 0068.022.005."""
import ctypes
import itertools
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

R = Path(__file__).resolve().parents[1]
EXAMPLE = R / 'examples' / 'storage'


def laser(*args, ok=True):
    result = subprocess.run([sys.executable, '-B', R / 'laser.py', *args], text=True, capture_output=True, timeout=90)
    assert result.returncode == (0 if ok else 2), result.stdout + result.stderr
    return result.stdout + result.stderr


def build_disk(source, folder, name):
    lib = folder / (name + ('.dylib' if sys.platform == 'darwin' else '.so'))
    laser('build', source / 'disk.lsrr', '-o', lib)
    disk = ctypes.CDLL(str(lib))
    for f, n in [(disk.live, 4), (disk.replay, 5)]:
        f.argtypes, f.restype = [ctypes.c_uint32] * n, ctypes.c_uint64
    return disk


def check_service(folder):
    disk = build_disk(EXAMPLE, folder, 'disk')
    path = folder / 'words'
    count = 0
    for (old, new), fail, cut, keep in itertools.product([(0x76543210, 0x89abcdef), (42, 42)], range(4), range(4), range(32)):
        error = fail if fail == 1 or fail == 2 and cut > 0 or fail == 3 and cut == 3 else 0
        published = error not in (1, 2) and cut >= 2
        expected = new if published and (cut == 3 and not error or keep & 16) else old
        for _ in range(2):
            with path.open('w+b', buffering=0) as f:
                f.write(struct.pack('=7I', 0, 0, 0, 0, fail, 0, old))
                seen = disk.live(f.fileno(), new, cut, keep)
            words = struct.unpack('=7I', path.read_bytes())
            assert words[5] == expected
            assert words[3] == published
            if error == 1:
                assert words[1] == new & 65535
            if error == 2:
                mask = sum(255 << (8 * i) for i in range(4) if keep & (1 << i))
                assert words[2] == new & mask
            assert seen == disk.replay(old, new, cut, keep, fail) == ((error << 32) | expected), (old, new, fail, cut, keep)
            if error:
                # Reopen from the recovered value. A fresh session owns the inactive slot.
                with path.open('w+b', buffering=0) as f:
                    f.write(struct.pack('=7I', 0, 0, 0, 0, 0, 0, words[5]))
                    assert disk.live(f.fileno(), new, 3, 0) == disk.replay(expected, new, 3, 0, 0) == new
            count += 1
    print(f'{count} storage executions agree')


def check_law(folder):
    journal = EXAMPLE / 'journal.lsrr'
    proof = laser('check', journal, '--seconds', '10')
    assert 'recovered: proved' in proof and 'retry: proved' in proof, proof
    # Without the first sync, the selector and only the low byte survive. No error is injected.
    bad = folder / 'journal.lsrr'
    mutant = journal.read_text().replace('d = step(d, SYNC, kept)', 'pass', 1)
    bad.write_text(mutant + """
law torn():
	assert replay(0x76543210, 0x89abcdef, 2, 17, 0) == 0x89abcdef
""")
    r = subprocess.run([sys.executable, '-B', R / 'laser.py', 'check', bad, 'recovered', 'torn', '--seconds', '5'], capture_output=True, text=True, timeout=45)
    assert r.returncode == 1, r
    for name in ('recovered', 'torn'):
        assert f'{name}: the assert is false' in r.stdout + r.stderr, r
    for name in ('disk.lsrr', 'disk.c'):
        (folder / name).write_bytes((EXAMPLE / name).read_bytes())
    broken = build_disk(folder, folder, 'missing')
    with (folder / 'torn').open('w+b', buffering=0) as f:
        f.write(struct.pack('=7I', 0, 0, 0, 0, 0, 0, 0x76543210))
        assert broken.live(f.fileno(), 0x89abcdef, 2, 17) == broken.replay(0x76543210, 0x89abcdef, 2, 17, 0) == 0xef
    print("Both laws hold. Without the first sync both backends recover only 0xef.")
    laser('build', journal, '--allow', 'none', '-o', folder / 'model.c')
    disk = EXAMPLE / 'disk.lsrr'
    assert 'extern file_step' in laser('build', disk, '--allow', 'none', '-o', folder / 'host.c', ok=False)
    assert 'extern file_step' not in laser('effects', disk, 'replay')
    assert 'live -> replace[host] -> host -> extern file_step' in laser('effects', disk, 'live')
    extra = folder / 'extra.lsrr'
    extra.write_text(journal.read_text() + "\n" + disk.read_text().replace("use journal", "extern fn note_io()").replace("let result =", "note_io()\n\tlet result ="))
    assert 'note_io' in laser('build', extra, '-o', folder / 'extra.c', ok=False)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as tmp:
        check_service(Path(tmp))
        check_law(Path(tmp))
