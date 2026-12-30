"""Exercise the same append predicate in checked Laser and a wide-integer oracle."""
import ctypes
from pathlib import Path
import subprocess as sp
import sys
import tempfile
from dispatch import LASER, HERE


def test(folder):
    src = HERE / "length.lsr"
    target = folder / ("length.dylib" if sys.platform == "darwin" else "length.so")
    sp.run([*LASER, "build", src, "-o", target], check=True)
    fits = ctypes.CDLL(str(target)).fits
    fits.argtypes = (ctypes.c_uint32,) * 3
    fits.restype = ctypes.c_bool
    for limit in (31, 2**31 - 1, 2**32 - 1):
        for a in (0, 1, limit - 1, limit, 2**32 - 1):
            for b in (0, 1, 2, limit):
                assert fits(a, b, limit) == (a + b <= limit)
    sp.run([*LASER, "stops", src], check=True)
    bad = folder / "wrapping.lsr"
    bad.write_text(src.read_text().replace("used <= limit and extra <= limit - used", "used +% extra <= limit"))
    result = sp.run([*LASER, "stops", bad], capture_output=True, text=True)
    assert result.returncode == 1 and "fits" in result.stdout and "gives" in result.stdout, result
    print("60 native length checks and wrapping control")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as d:
        test(Path(d))
