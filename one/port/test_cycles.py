from pathlib import Path
import subprocess as sp
import sys
import tempfile

from cycles import changes

A = """pub fn begin(n: u32) -> u32: return middle(n)
fn middle(n: u32) -> u32: return last(n)
fn last(n: u32) -> u32: return n
"""
MUTUAL = A.replace("return n", "return begin(n)")
DIRECT = A.replace("return n", "return last(n)")
BOUNDED = A.replace(" return n", "\n\tif n == 0: return 0\n\treturn last(n - 1)")
LOOP = A.replace(" return n", "\n\tvar i = n\n\twhile i > 0: i -= 1\n\treturn i")


def test():
    with tempfile.TemporaryDirectory() as temp:
        old, new = [Path(temp, f"{n}.lsr") for n in ("old", "new")]
        def compare(a, b):
            old.write_text(a)
            new.write_text(b)
            return list(changes(old, new))

        assert not compare(A, "\n" + A)
        assert not compare(MUTUAL, "\n" + MUTUAL)
        assert compare(A, DIRECT) == ["new.lsr:3: new call in a cycle: last -> last"]
        assert compare(A, MUTUAL) == ["new.lsr:3: new call in a cycle: last -> begin -> middle -> last"]
        assert "cycle" in compare(A, BOUNDED)[0]  # A legitimate change.
        assert not compare(BOUNDED, DIRECT)       # The same edge, with a broken base case.
        assert "while count 0 -> 1" in compare(A, LOOP)[0]
        assert not compare(LOOP, LOOP.replace("i -= 1", "i -= 0"))
        for invalid in (None, "fn (", "fn missing(): nope()"):
            old.unlink(missing_ok=True)
            if invalid:
                old.write_text(invalid)
            result = sp.run([sys.executable, "-B", Path(__file__).with_name("cycles.py"), old, new],
                            text=True, capture_output=True)
            assert result.returncode == 2 and "unavailable" in result.stderr, result
        print("11 cycle comparisons, including known misses and errors")


if __name__ == "__main__":
    test()
